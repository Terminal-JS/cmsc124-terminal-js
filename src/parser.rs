// [FILENAME]: parser.rs
use crate::expr::Expr;
use crate::stmt::Stmt;
use crate::token::Token;
use crate::token_type::TokenType;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,

    // expression mode: line of the first token of the current expression.
    fence_line: usize,

    // true after parse_program() is called, false after parse() is called.
    statement_mode: bool,

    // whether the parser is running in REPL mode or not
    repl: bool,

    errors: Vec<ParseError>, // collects errors encountered during parsing
}

#[derive(Debug)]
pub struct ParseError {
    pub message: String,
}

 //  ParseResult<T> = one node or one error 
 // ParseResult<T, E> = lets parse() / parse_program() return a vector of nodes or a vector of errors
type ParseResult<T, E = ParseError> = Result<T, E>;

impl Parser {
    // creates an instance of a Parser struct (expression mode by default)
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            current: 0,
            fence_line: 0,
            statement_mode: false,
            repl: false,
            errors: Vec::new(),
        }
    }

    // expression mode 
    pub fn parse(&mut self) -> ParseResult<Vec<Expr>, Vec<ParseError>> {
        self.statement_mode = false;

        let mut exprs = Vec::new();
        let mut errors = Vec::new();

        while !self.is_at_end() {
            match self.expression_line() {
                Ok(expr) => exprs.push(expr),
                Err(err) => {
                    errors.push(err);
                    self.synchronize()
                }
            }
        }
        if errors.is_empty() {
            Ok(exprs)
        } else {
            Err(errors)
        }
    }

    // one expression that must end where its line ends
    pub fn expression_line(&mut self) -> ParseResult<Expr> {
        self.fence_line = self.peek().line();

        let expr = self.expression()?;

        // anything else on the same line is leftover
        if !self.is_at_end() && self.peek().line() == self.fence_line {
            // checks wether parser reached end of token stream
            return Err(self.error(self.peek(), "Expect end of expression"));
        }
        Ok(expr)
    }

    // after an error, discard the rest of the bad line
    // no infinite loop: the first token of every expression
    // is on fence_line, so at least one token is always consumed

    fn synchronize(&mut self) {
        while !self.is_at_end() && self.peek().line() == self.fence_line {
            self.advance();
        }
    }

    // Statement mode: parse a whole program
    // program   -> declaration* EOF
    // Returns every statement if the program is syntactically valid, or every
    // error found. Errors are collected, not fatal: after each one the parser
    // synchronizes and keeps going, so one run reports many mistakes.
    pub fn parse_program(&mut self, repl: bool) -> ParseResult<Vec<Stmt>, Vec<ParseError>> {
        self.statement_mode = true;
        self.repl = repl;
        self.errors.clear();

        let mut stmts = Vec::new();
        while !self.is_at_end() {
            if let Some(stmt) = self.declaration_or_recover() {
                stmts.push(stmt);
            }
        }

        if self.errors.is_empty() {
            Ok(stmts)
        } else {
            Err(std::mem::take(&mut self.errors))
        }
    }

    // one declaration, or recover from an error and return None
    fn declaration_or_recover(&mut self) -> Option<Stmt> {
        let before = self.current;
        match self.declaration() {
            Ok(stmt) => Some(stmt),
            Err(err) => {
                self.errors.push(err);
                self.synchronize_stmt(before);
                None
            }
        }
    }

    // declaration -> funDecl | varDecl | productDecl | statement
    fn declaration(&mut self) -> ParseResult<Stmt> {
        if self.match_any(&[TokenType::Var]) {
            return self.var_declaration();
        }

        if self.match_any(&[TokenType::Fun]) {
            return self.fun_declaration();
        }

        if self.match_any(&[TokenType::Product]) {
            return self.product_declaration();
        }
        self.statement()
    }

    // varDecl -> "var" IDENTIFIER ( "=" expression )? ";"
    fn var_declaration(&mut self) -> ParseResult<Stmt> {
        let name = self
            .consume(TokenType::Identifier, "Expect variable name.")?
            .clone();

        let initializer = if self.match_any(&[TokenType::Equal]) {
            Some(self.expression()?)
        } else {
            None
        };

        self.expect_semicolon("Expect ';' after variable declaration.")?;
        Ok(Stmt::Var { name, initializer })
    }

    // productDecl -> "product" IDENTIFIER "price" expression "stock" expression ";"
    fn product_declaration(&mut self) -> ParseResult<Stmt> {
        let name = self
            .consume(TokenType::Identifier, "Expect product name after 'product'.")?
            .clone();
        self.consume(TokenType::Price, "Expect 'price' after product name.")?;
        let price = self.expression()?;
        self.consume(TokenType::Stock, "Expect 'stock' after product price.")?;
        let stock = self.expression()?;

        self.expect_semicolon("Expect ';' after product declaration.")?;
        Ok(Stmt::Product { name, price, stock })
    }

    // funDecl -> "fun" IDENTIFIER "(" parameters? ")" block
    fn fun_declaration(&mut self) -> ParseResult<Stmt> {
        let name = self
            .consume(TokenType::Identifier, "Expect function name after 'fun'.")?
            .clone();

        self.consume(TokenType::LeftParen, "Expect '(' after function name.")?;

        let mut params = Vec::new();
        if !self.check(TokenType::RightParen) {
            loop {
                let param = self
                    .consume(TokenType::Identifier, "Expect parameter name.")?
                    .clone();
                params.push(param);

                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }

        self.consume(TokenType::RightParen, "Expect ')' after parameters.")?;
        self.consume(TokenType::LeftBrace, "Expect '{' after parameters.")?;
        let body = self.block()?;

        Ok(Stmt::Fun {
            name, params, body
        })
    }

    // statement -> returnStmt | showStmt | whileStmt | checkStmt | block | exprStmt
    fn statement(&mut self) -> ParseResult<Stmt> {
        if self.match_any(&[TokenType::Return]) {
            return self.return_statement();
        }
        
        if self.match_any(&[TokenType::Show]) {
            return self.show_stmt();
        }

        if self.match_any(&[TokenType::While]) {
            return self.while_statement();
        }

        if self.match_any(&[TokenType::Check]) {
            return self.check_statement();
        }

        if self.match_any(&[TokenType::LeftBrace]) {
            return Ok(Stmt::Block(self.block()?));
        }

        self.expression_stmt()
    }

    // returnStmt -> "return" expression? ";"
    fn return_statement(&mut self) -> ParseResult<Stmt> {
        let keyword = self.previous().clone();
        let value = if !self.check(TokenType::Semicolon) && !self.is_at_end() {
            Some(self.expression()?)
        } else {
            None
        };

        self.expect_semicolon("Expect ';' after return value.")?;
        Ok(Stmt::Return { keyword, value })
    }

    // showStmt -> "show" expression ";"
    fn show_stmt(&mut self) -> ParseResult<Stmt> {
        let value = self.expression()?;
        self.expect_semicolon("Expect ';' after value.")?;
        Ok(Stmt::Show(value))
    }

    // exprStmt -> expression ";"
    fn expression_stmt(&mut self) -> ParseResult<Stmt> {
        let expr = self.expression()?;
        self.expect_semicolon("Expect ';' after expression.")?;
        Ok(Stmt::Expression(expr))
    }

    // block -> "{" declaration* "}"      ('{' was already consumed)
    fn block(&mut self) -> ParseResult<Vec<Stmt>> {
        let mut stmts = Vec::new();
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            stmts.push(self.declaration()?);
        }
        self.consume(TokenType::RightBrace, "Expect '}' after block.")?;
        Ok(stmts)
    }

    // every statement ends with ';'. in the REPL the last one may omit it,
    // so typing `2 + 3` at the prompt works.
    fn expect_semicolon(&mut self, message: &str) -> ParseResult<()> {
        if self.check(TokenType::Semicolon) {
            self.advance();
            return Ok(());
        }
        if self.repl && self.is_at_end() {
            return Ok(());
        }
        Err(self.error(self.peek(), message))
    }

    // after an error, skip to a safe place to resume: just past a ';', or
    // right before a keyword that starts a statement.
    // always makes progress, otherwise a bad token loops forever and the
    // harness times out: if the failed statement consumed nothing, consume
    // one token here.
    fn synchronize_stmt(&mut self, before: usize) {
        if self.current == before && !self.is_at_end() {
            self.advance();
        }
        while !self.is_at_end() {
            if self.previous().token_type() == TokenType::Semicolon {
                return;
            }
            if self.is_statement_start() {
                return;
            }
            self.advance();
        }
    }

    // to be refactored
    fn is_statement_start(&self) -> bool {
        matches!(
            self.peek().token_type(),
            TokenType::Var
                | TokenType::Product
                | TokenType::Sell
                | TokenType::Restock
                | TokenType::Expense
                | TokenType::Calculate
                | TokenType::Show
                | TokenType::Check
                | TokenType::While
                | TokenType::Return
        )
    }



    // +-------------------------------+
    // | Precedence Chaining           |
    // +-------------------------------+

    // expression -> assignment
    fn expression(&mut self) -> ParseResult<Expr> {
        self.assignment()
    }

    // assignment -> IDENTIFIER "=" assignment | or
    // right-associative: a = b = 3 is a = (b = 3)
    fn assignment(&mut self) -> ParseResult<Expr> {
        // parse the left side as an ordinary expression first
        let expr = self.logic_or()?;

        if self.match_any(&[TokenType::Equal]) {
            let equals = self.previous().clone();
            let value = self.assignment()?;

            // only a bare name can be assigned to: 1 = 2 and (a) = 2 are errors
            return match expr {
                Expr::Variable(name) => Ok(Expr::Assign { name, value: Box::new(value) }),
                _ => Err(self.error(&equals, "Invalid assignment target.")),
            };
        }

        Ok(expr)
    }

    // or -> and
    fn logic_or(&mut self) -> ParseResult<Expr> {
        let mut expr = self.logic_and()?;

        while self.match_any(&[TokenType::Or]) {
            let operator = self.previous().clone();
            let right = self.logic_and()?;
            expr = Expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    // and -> equality
    fn logic_and(&mut self) -> ParseResult<Expr> {
        let mut expr = self.equality()?;

        while self.match_any(&[TokenType::And]) {
            let operator = self.previous().clone();
            let right = self.equality()?;
            expr = Expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            }
        }
        Ok(expr)
    }

    // equality -> comparison
    fn equality(&mut self) -> ParseResult<Expr> {
        // left comparison
        let mut expr = self.comparison()?;

        // checks if it match ( "!=" | "==" )
        while self.match_any(&[TokenType::BangEqual, TokenType::EqualEqual]) {
            let operator = self.previous().clone();

            // left comparison
            let right = self.comparison()?;

            // creates BT comparison ( ( "!=" | "==" ) comparison )*
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    // comparison -> term
    fn comparison(&mut self) -> ParseResult<Expr> {
        // left term
        let mut expr = self.term()?;

        // checks if match any ( ">" | ">=" | "<" | "<=" )
        while self.match_any(&[
            TokenType::Greater,
            TokenType::GreaterEqual,
            TokenType::Less,
            TokenType::LessEqual,
        ]) {
            let operator = self.previous().clone();
            // right term
            let right = self.term()?;

            // term ( ( ">" | ">=" | "<" | "<=" ) term )*
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    // term -> factor
    fn term(&mut self) -> ParseResult<Expr> {
        // left factor
        let mut expr = self.factor()?;

        // checks if matches any ( "-" | "+" )
        while self.match_any(&[TokenType::Minus, TokenType::Plus]) {
            let operator = self.previous().clone();
            // right factor
            let right = self.factor()?;
            // factor ( ( "-" | "+" ) factor )*
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    // factor -> unary
    fn factor(&mut self) -> ParseResult<Expr> {
        // left unary
        let mut expr = self.unary()?;

        while self.match_any(&[TokenType::Slash, TokenType::Star]) {
            let operator = self.previous().clone();
            // right unary
            let right = self.unary()?;
            // unary ( ( "/" | "*" ) unary )*
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    // unary -> primary
    fn unary(&mut self) -> ParseResult<Expr> {
        // checks if matches any ( "!" | "-" )
        if self.match_any(&[TokenType::Bang, TokenType::Minus]) {
            let operator = self.previous().clone();
            let right = self.unary()?;

            // ( "!" | "-" ) unary
            return Ok(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }

        self.call()
    }

    // parse comma-separated arguments expressions up to ')' and captures ')'
    fn finish_call(&mut self, callee: Expr) -> ParseResult<Expr> {
        let mut arguments = Vec::new();

        // parse over inside the block
        // skip if already ')'
        if !self.check(TokenType::RightParen) {
            loop {
                // parse expression
                arguments.push(self.expression()?);
                
                // if no comma to separate args, stop
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }

        // consume ')'
        let paren = self
            .consume(TokenType::RightParen, "Expect ')' after arguments.")?
            .clone();

        Ok(Expr::Call {
            callee: Box::new(callee),
            paren,
            arguments,
        })
    }

    // call -> primary
    fn call(&mut self) -> ParseResult<Expr> {
        // parse the base callee first (identifier, grouping, or another call)
        let mut expr = self.primary()?;

        // loop handles zero, one, or chained calls
        while self.match_any(&[TokenType::LeftParen]) {
            expr = self.finish_call(expr)?;
        }
        Ok(expr)
    }

    // primary -> NUMBER | STRING | "true" | "false" | "nil"
    //      | "stock" IDENTIFIER | "price" IDENTIFIER
    //      | "revenue" | "profit"
    //      | "(" expression ")"
    fn primary(&mut self) -> ParseResult<Expr> {
        // NUMBER | STRING | "true" | "false" | "nil"
        if self.match_any(&[
            TokenType::Number,
            TokenType::String,
            TokenType::False,
            TokenType::True,
            TokenType::Nil,
        ]) {
            // Expr::Literal wraps the whole token, so we just clone
            // whatever we matched straight into the node.
            return Ok(Expr::Literal(self.previous().clone()));
        }

        // a variable read
        if self.match_any(&[TokenType::Identifier]) {
            return Ok(Expr::Variable(self.previous().clone()));
        }

        // "stock" IDENTIFIER
        if self.match_any(&[TokenType::Stock]) {
            let name = self
                .consume(TokenType::Identifier, "Expect product name after 'stock'.")?
                .clone();
            return Ok(Expr::Stock(name));
        }

        // "price" IDENTIFIER
        if self.match_any(&[TokenType::Price]) {
            let name = self
                .consume(TokenType::Identifier, "Expect product name after 'price'.")?
                .clone();
            return Ok(Expr::Price(name));
        }

        // "revenue" | "profit"
        if self.match_any(&[TokenType::Revenue]) {
            return Ok(Expr::Revenue(self.previous().clone()));
        }

        if self.match_any(&[TokenType::Profit]) {
            return Ok(Expr::Profit(self.previous().clone()));
        }

        // or another expression
        if self.match_any(&[TokenType::LeftParen]) {
            let expr = self.expression()?;
            self.consume(TokenType::RightParen, "Expect ')' after expression.")?;
            return Ok(Expr::Grouping(Box::new(expr)));
        }

        Err(self.error(self.peek(), "Expect expression."))
    }

    // for "while" expression block
    fn while_statement(&mut self) -> Result<Stmt, ParseError> {
        let condition = self.expression()?;

        self.consume(TokenType::LeftBrace, "Expect '{' before while loop body.")?;
        let body = self.block()?;

        Ok(Stmt::While { condition, body })
    }

    fn check_statement(&mut self) -> ParseResult<Stmt> {
        let condition = self.expression()?;
        
        self.consume(TokenType::LeftBrace, "Expect '{' before check body.")?;
        let then_branch = self.block()?;
        
        let else_branch = if self.match_any(&[TokenType::Else]) {
            self.consume(TokenType::LeftBrace, "Expect '{' before else body.")?;
            Some(self.block()?)
        } else {
            None
        };

        Ok(Stmt::Check {
            condition,
            then_branch,
            else_branch,
        })
    }

    // Helper Functions
    fn match_any(&mut self, types: &[TokenType]) -> bool {
        for t in types {
            if self.check(*t) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> ParseResult<&Token> {
        if self.check(token_type) {
            return Ok(self.advance());
        }
        Err(self.error(self.peek(), message))
    }

    fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }

        // expression mode only: a token on a later line is never part of
        // the current expression. statement mode ignores lines entirely.
        if !self.statement_mode && self.peek().line() != self.fence_line {
            return false;
        }

        self.peek().token_type() == token_type
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    pub fn is_at_end(&self) -> bool {
        self.peek().token_type() == TokenType::Eof
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn error(&self, token: &Token, message: &str) -> ParseError {
        let formatted = if self.statement_mode {
            // statement mode: report where the bad token actually is
            if token.token_type() == TokenType::Eof {
                format!("[line {}] Error at end: {}", token.line(), message)
            } else {
                format!("[line {}] Error at '{}': {}", token.line(), token.lexeme(), message)
            }
        } else {
            // expression mode: if the offending token is EOF or on a later
            // line, report at the end of the line the expression started on
            let ran_out = token.token_type() == TokenType::Eof
                || token.line() != self.fence_line;

            if ran_out {
                format!("[line {}] Error at end: {}", self.fence_line, message)
            } else {
                format!("[line {}] Error at '{}': {}", token.line(), token.lexeme(), message)
            }
        };
        eprintln!("{}", formatted);
        ParseError { message: formatted }
    }
}

   
