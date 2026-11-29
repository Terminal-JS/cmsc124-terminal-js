// [FILENAME]: interpreter.rs
// [DESC]:     walks expressions and statements. owns all runtime state:
//             variable scopes (env), the shop's products (store), and the
//             running money totals.

use std::mem;

use crate::environment::{EnvRef, Environment};
use crate::evaluator::{
    check_binary_num, check_unary_num, literal_value, EvalResult, RuntimeError,
};
use crate::expr::Expr;
use crate::stmt::Stmt;
use crate::store::{Product, Store};
use crate::token::Token;
use crate::token_type::TokenType;
use crate::value::Value;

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
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {

    pub fn new() -> Self {
        Interpreter {
            env: Environment::new_ref(),
            store: Store::new(),
            revenue: 0.0,
            costs: 0.0,
            expenses: 0.0,
        }
    }
    
    
    // Expressions

    

    pub fn execute(&mut self, stmt: &Stmt) -> Result<(), RuntimeError> {
        todo!()
    }

    fn exec_product(&mut self, name: &Token, price: &Expr, stock: &Expr) -> Result<(), RuntimeError> {
            todo!()
    }
}