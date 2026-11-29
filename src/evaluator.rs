// [FILENAME]: evaluator.rs
// [DESC]:     walks an expression tree and computes its value

use std::fmt;

use crate::token::Token;
use crate::token_type::{Literal, TokenType};
use crate::value::Value;

// a runtime error remembers the line of the token that caused it,
// which is why the parser stores whole tokens in the tree
#[derive(Debug)]
pub struct RuntimeError {
    pub message: String,
    pub line: usize,
}

impl RuntimeError {
    pub fn new(token: &Token, message: &str) -> Self {
        RuntimeError { message: message.to_string(), line: token.line() }
    }
}

// display method for runtime errors
impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[line {}] Runtime error: {}", self.line, self.message)
    }
}

pub type EvalResult = Result<Value, RuntimeError>;

// the scanner already computed the value, so a literal is just a lookup
pub fn literal_value(token: &Token) -> Value {
    match token.token_type() {
        TokenType::True => Value::Bool(true),
        TokenType::False => Value::Bool(false),
        TokenType::Number => match token.literal() {
            Literal::Number(n) => Value::Number(*n),
            _ => Value::Nil,
        },
        TokenType::String => match token.literal() {
            Literal::Str(s) => Value::Str(s.clone()),
            _ => Value::Nil,
        },
        _ => Value::Nil,
    }
}

// type checks are written once and called from every operator.
// they run on values, after the operands were evaluated
pub fn check_unary_num(operator: &Token, value: &Value) -> Result<f64, RuntimeError> {
    match value {
        Value::Number(n) => Ok(*n),
        _ => Err(RuntimeError::new(operator, "Operand must be a number.")),
    }
}

pub fn check_binary_num(
    operator: &Token,
    left: &Value,
    right: &Value,
) -> Result<(f64, f64), RuntimeError> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok((*a, *b)),
        _ => Err(RuntimeError::new(operator, "Operands must be numbers.")),
    }
}