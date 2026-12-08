// [FILENAME]: value.rs
// [DESC]:     runtime values produced by the evaluator

use std::fmt;
use std::rc::Rc;

use crate::environment::EnvRef;
use crate::stmt::Stmt;
use crate::store::Store;
use crate::token::Token;


#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<Token>,
    pub body: Vec<Stmt>,
    pub closure: EnvRef,
}

pub type NativeFnPtr = fn(&mut Store, &[Value]) -> Result<Value, String>;

#[derive(Debug, Clone)]
pub struct NativeFn {
    pub name: String,
    pub arity: usize,
    pub func: NativeFnPtr,
}

// a tagged union: one type that can hold any value our language has.
// matching on the tag is how we ask a value what it currently is,
// and the compiler warns us if a case is forgotten
#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Nil,
    Function(Rc<Function>),
    Native(Rc<NativeFn>),
}

impl Value {
    // the one place that decides what counts as true.
    // rule: only false and nil are falsey; everything else
    // (including 0 and "") is truthy
    pub fn is_truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }
}

//   numbers: no trailing ".0" (5.0 prints as 5)
//   strings: without quotes
//   nil:     "nil"
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Number(n) => {
                // the size check keeps huge floats from overflowing i64
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::Str(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Nil => write!(f, "nil"),
            Value::Function(func) => write!(f, "<fn {}>", func.name),
            Value::Native(native) => write!(f, "<native fn {}>", native.name),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b))  => a == b,
            (Value::Str(a), Value::Str(b))  => a == b,
            (Value::Bool(a), Value::Bool(b))    => a == b,
            (Value::Nil, Value::Nil) => true,
            (Value::Function(a), Value::Function(b)) => Rc::ptr_eq(a, b),
            (Value::Native(a), Value::Native(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}