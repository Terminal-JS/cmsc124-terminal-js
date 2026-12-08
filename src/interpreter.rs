// [FILENAME]: interpreter.rs
// [DESC]:     walks expressions and statements. owns all runtime state:
//             variable scopes (env), the shop's products (store), and the
//             running money totals.

use std::mem;
use std::rc::Rc;

use crate::environment::{EnvRef, Environment};
use crate::evaluator::{
    check_binary_num, check_unary_num, literal_value, EvalResult, RuntimeError,
};
use crate::expr::Expr;
use crate::stmt::Stmt;
use crate::store::{Product, Store};
use crate::token::Token;
use crate::token_type::TokenType;
use crate::constants::MAX_CALL_DEPTH;
use crate::value::{Function, Value};

pub struct Interpreter {
    // the scope statements currently run in. a block swaps this for a child
    //  scope swaps it back afterwards, so it is a shared handle (EnvRef) 
    env: EnvRef,
    // products live here, apart from variables: a product is a store state,
    // not a variable, so 'stock x' never sees a 'var x' and vice versa
    store: Store,
    revenue: f64,
    costs: f64,
    expenses: f64,
    call_depth: usize,
}

pub enum ExecFlow {
    Normal,
    Return(Value),
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {

    pub fn new() -> Self {
        let interpreter = Interpreter{
            env:        Environment::new_ref(),
            store:      Store::new(),
            revenue:    0.0,
            costs:      0.0,
            expenses:   0.0,
            call_depth: 0,
        };
        crate::natives::register(&interpreter.env);
        interpreter
    }
    

    fn check_call_depth(&mut self, paren: &Token) -> Result<(), RuntimeError> {
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(RuntimeError::new(paren, "Max call depth exceeded."));
        }
        self.call_depth += 1;
        Ok(())
    }


    fn check_arity(paren: &Token, expected: usize, actual: usize) -> Result<(), RuntimeError> {
        if expected != actual {
            return Err(RuntimeError::new(
                paren,
                &format!("Expected {expected} arguments but got {actual}."),
            ));
        }
        Ok(())
    }
    
    // Expressions
    // evaluates one expression tree and returns its value,
    // or a RuntimeError if the tree can't be evaluated
    pub fn evaluate(&mut self, expr: &Expr) -> EvalResult {
        // ask which kind of node we were given, and handle that kind
        match expr {
            // literals, grouping, unary

            // literal_value turns the token into a Value
            Expr::Literal(token) => Ok(literal_value(token)),

            // parentheses only mattered when the parser built the tree.
            // at runtime, just evaluate what is inside them
            Expr::Grouping(inner) => self.evaluate(inner),

            // unary
            Expr::Unary { operator, right } => {
                // evaluate the operand first, because the operator needs a
                // finished value to work on. if this fails, `?` returns the
                // error from evaluate() immediately.
                // the new `right` is a Value and hides the old `right`,
                // which was a subtree
                let right = self.evaluate(right)?;
                
                // check which operator it is
                match operator.token_type() {
                    // arithmetic negation: only numbers can be negated.
                    // check_unary_num returns the f64, or a runtime
                    // error carrying the operator's line (so -"hi" fails here)
                    TokenType::Minus => {
                        let n = check_unary_num(operator, &right)?;
                        Ok(Value::Number(-n))
                    }
                    // logical not: (only false and nil are falsey, so !0 is false)
                    TokenType::Bang => Ok(Value::Bool(!right.is_truthy())),

                    // no other unary operator exists. return an error
                    _ => Err(RuntimeError::new(operator, "Unknown unary operator.")),
                }
            }

            Expr::Binary { left, operator, right } => {
                // evaluation order is fixed: left, then right
                let left = self.evaluate(left)?;
                let right = self.evaluate(right)?;
                self.apply_binary(operator, left, right)
            }

            // and / or short-circuit and return the deciding operand itself
            // so nil or "hello" produces "hello"
            Expr::Logical {left, operator, right} => {
                let left_val = self.evaluate(left)?;

                match operator.token_type() {
                    TokenType::Or => {  // short-circuit: return left's truthiness val
                        if left_val.is_truthy() { return Ok(left_val); }
                    }

                    TokenType::And => {  // short-circuit: return right's truthiness val
                        if !left_val.is_truthy() { return Ok(left_val); }
                    }
                    
                    _ => return Err(RuntimeError::new(operator, "Unknown logical operator.")),
                }

                // evaluate right operand if checks above fails
                self.evaluate(right)
            }

            Expr::Variable(name) => self
                .env
                .borrow()
                .get(name.lexeme())
                .ok_or_else(|| undefined_variable(name)),

            // assignment never creates binding: it updates the nearest 
            // existing one or fails. the right side is evaluated first so
            // no borrow of the env is held while it runs
            Expr::Assign {name, value} => {
                let value = self.evaluate(value)?;
                if self.env
                    .borrow_mut()
                    .assign(name.lexeme(), value.clone()) {
                        Ok(value)
                } else {
                    Err(undefined_variable(name))
                }
            }

            // SukiScript values
            Expr::Stock(name) => self.product(name).map(|p| Value::Number(p.stock)),
            Expr::Price(name) => self.product(name).map(|p| Value::Number(p.price)),
            Expr::Revenue(_) => Ok(Value::Number(self.revenue)),
            Expr::Profit(_) => {
                Ok(Value::Number(self.revenue - self.costs - self.expenses))
            }

            Expr::Call { callee, paren, arguments } => {
                let callee_val = self.evaluate(callee)?;
                let mut args = Vec::with_capacity(arguments.len());
                for arg in arguments {
                    args.push(self.evaluate(arg)?);
                }

                let arity = match &callee_val {
                    Value::Function(func) => func.params.len(),
                    Value::Native(native) => native.arity,
                    _ => return Err(RuntimeError::new(paren, "Can only call functions.")),
                };

                Self::check_arity(paren, arity, args.len())?;

                match callee_val {
                    Value::Function(func) => {
                        self.check_call_depth(paren)?;

                        let scope = Environment::child_of(&func.closure);
                        for (param, arg_val) in func.params.iter().zip(args) {
                            scope.borrow_mut().define(param.lexeme(), arg_val);
                        }

                        let flow_res = self.execute_block(&func.body, scope);
                        self.call_depth -= 1;

                        match flow_res? {
                            ExecFlow::Return(val) => Ok(val),
                            ExecFlow::Normal => Ok(Value::Nil),
                        }
                    }

                    Value::Native(native) => (native.func)(&mut self.store, &args)
                        .map_err(|msg| RuntimeError::new(paren, &msg)),
                    
                    _ => unreachable!(),
                }
            }
        }
    }
            

    fn apply_binary(&self, operator: &Token, left: Value, right: Value) -> EvalResult {

        match operator.token_type() {
            // + adds two numbers or joins two strings, nothing else
            TokenType::Plus => match (&left, &right) {
                (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{a}{b}"))),
                _ => Err(RuntimeError::new(
                    operator,
                    "Operands must be two numbers or two strings.",
                )),
            },
            TokenType::Minus => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                Ok(Value::Number(a - b))
            }
            TokenType::Star => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                Ok(Value::Number(a * b))
            }
            TokenType::Slash => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                if b == 0.0 {
                    return Err(RuntimeError::new(operator, "Division by zero."));
                }
                Ok(Value::Number(a / b))
            }

            TokenType::Percent => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                if b == 0.0 {
                    return Err(RuntimeError::new(operator, "Division by zero."));
                }
                Ok(Value::Number(a % b))
            }

            // comparison and equality
            TokenType::Greater => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                Ok(Value::Bool(a > b))
            }
            TokenType::GreaterEqual => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                Ok(Value::Bool(a >= b))
            }
            TokenType::Less => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                Ok(Value::Bool(a < b))
            }
            TokenType::LessEqual => {
                let (a, b) = check_binary_num(operator, &left, &right)?;
                Ok(Value::Bool(a <= b))
            }
            // equality works on any pair of types; values of different
            // types are never equal (1 == "1" is false, no error)
            TokenType::EqualEqual => Ok(Value::Bool(left == right)),
            TokenType::BangEqual => Ok(Value::Bool(left != right)),

            _ => Err(RuntimeError::new(operator, "Unknown binary operator.")),
        }
    }

    // looks up a product by name, or reports it as unknown
    fn product(&self, name: &Token) -> Result<&Product, RuntimeError> {
        self.store
            .get(name.lexeme())
            .ok_or_else(|| {
                RuntimeError::new(name, &format!("Unknown product '{}'.", 
                name.lexeme()))
            })
    }
    

    // evaluates every expression in order, handing each value to `on_value`.
    // stops at the first runtime error. shared by file mode and the REPL
    pub fn evaluate_all(
        &mut self,
        exprs: &[Expr],
        mut on_value: impl FnMut(&Value),
    ) -> Result<(), RuntimeError> {
        for expr in exprs {
            on_value(&self.evaluate(expr)?);
        }
        Ok(())
    }

    // Statements

    // runs a whole program. in the REPL a bare expression statement prints
    // its value; in file mode it is evaluated and the value is discarded.
    // stops at the first runtime error
    pub fn run(&mut self, stmts: &[Stmt], repl: bool) -> Result<(), RuntimeError> {
        for stmt in stmts {
            match stmt {
                Stmt::Expression(expr) if repl => {
                    let value = self.evaluate(expr)?;
                    println!("{value}");
                }
                _ => { self.execute(stmt)?; }
            }
        }
        Ok(())
    }

    pub fn execute(&mut self, stmt: &Stmt) -> Result<ExecFlow, RuntimeError> {
        match stmt {
            Stmt::Show(expr) => {
                let value = self.evaluate(expr)?;
                println!("{value}");
                Ok(ExecFlow::Normal)
            }

            // value is computed for its side effects (assignment) and dropped
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(ExecFlow::Normal)
            }

            // a block gets a fresh scope enclosed by the current one
            Stmt::Block(stmts) => {
                let scope = Environment::child_of(&self.env);
                self.execute_block(stmts, scope)
            }

            //
            Stmt::While { condition, body } => {
                while self.evaluate(condition)?.is_truthy() {   // evaluates `condition` fresh on every iteration
                    // create new child environment
                    let scope = Environment::child_of(&self.env);
                    match self.execute_block(body, scope)? {
                        ExecFlow::Return(val) => return Ok(ExecFlow::Return(val)),
                        ExecFlow::Normal => {}
                    }
                }
                Ok(ExecFlow::Normal)
            }

            Stmt::Check {
                condition,
                then_branch,
                else_branch,
            } => {
                if self.evaluate(condition)?.is_truthy() {
                    // create a child scope of `&self.env`
                    let scope = Environment::child_of(&self.env);
                    self.execute_block(then_branch, scope)
                } else if let Some(else_stmts) = else_branch {
                    // when `condition` is `falsey`
                    let scope = Environment::child_of(&self.env);
                    self.execute_block(else_stmts, scope)
                } else {
                    // if `condition` is falsey and `else_branch` is `None`
                    Ok(ExecFlow::Normal)
                }
            }

            // `var x;` is nil. define always binds in the CURRENT scope and
            // never walks outward, which is what makes shadowing work.
            // redeclaring a name in the same scope is an error
            Stmt::Var { name, initializer } => {
                let value = match initializer {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Nil,
                };
                if self.env.borrow_mut().define(name.lexeme(), value) {
                    Ok(ExecFlow::Normal)
                } else {
                    Err(RuntimeError::new(
                        name,
                        &format!("Variable '{}' already declared in this scope.", name.lexeme()),
                    ))
                }
            }

            Stmt::Fun { name, params, body} => {
                let func = Rc::new(Function {
                    name: name.lexeme().to_string(),
                    params: params.clone(),
                    body: body.clone(),
                    closure: self.env.clone(),
                });

                if self.env.borrow_mut().define(name.lexeme(), Value::Function(func)) {
                    Ok(ExecFlow::Normal)
                } else {
                    Err(RuntimeError::new(
                        name,
                        &format!("Variable '{}' already declared in this scope.", name.lexeme()),
                    ))
                }
            }

            Stmt::Return { keyword, value  } => {
                if self.call_depth == 0 {
                    return Err(RuntimeError::new(keyword, "Cannot return from top-level code"));   
                }

                let val = match value {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Nil,
                };
                Ok(ExecFlow::Return(val))
            }

            Stmt::Product { name, price, stock } => {
                self.exec_product(name, price, stock)?;
                Ok(ExecFlow::Normal)
            }
        }
    }

    // runs `stmts` inside `scope`, then puts the previous scope back no
    // matter how we leave. without the restore, a runtime error in a block
    // would leave the REPL running inside a scope that has already ended
    pub fn execute_block(&mut self, stmts: &[Stmt], scope: EnvRef) -> Result<ExecFlow, RuntimeError> {
        let previous = mem::replace(&mut self.env, scope);

        let mut result = Ok(ExecFlow::Normal);
        for stmt in stmts {
            match self.execute(stmt) {
                Err(err) => {
                    result = Err(err);
                    break;
                }
                Ok(flow @ ExecFlow::Return(_)) => {
                    result = Ok(flow);
                    break;
                }
                Ok(ExecFlow::Normal) => {}
            }
        }

        self.env = previous;
        result
    }

    // product NAME price EXPR stock EXPR;
    // both expressions are evaluated before anything is stored, so a failed
    // declaration leaves the store untouched
    fn exec_product(&mut self, name: &Token, price: &Expr, stock: &Expr) -> Result<(), RuntimeError> {
        let price = self.evaluate(price)?;
        let stock = self.evaluate(stock)?;

        let price = match price {
            Value::Number(n) if n >= 0.0 => n,
            Value::Number(_) => return Err(RuntimeError::new(name, "Price cannot be negative.")),
            _ => return Err(RuntimeError::new(name, "Price must be a number.")),
        };
        let stock = match stock {
            Value::Number(n) if n >= 0.0 => n,
            Value::Number(_) => return Err(RuntimeError::new(name, "Stock cannot be negative.")),
            _ => return Err(RuntimeError::new(name, "Stock must be a number.")),
        };

        if self.store.contains(name.lexeme()) {
            return Err(RuntimeError::new(
                name,
                &format!("Product '{}' already exists.", name.lexeme()),
            ));
        }

        self.store.define(name.lexeme(), Product { price, stock });
        Ok(())
    }
}

fn undefined_variable(name: &Token) -> RuntimeError {
    RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme()))
}
