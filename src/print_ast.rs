// [FILENAME]: print_ast.rs
// [DESC]:     prints the Abstract Syntax Tree as an algebraic-like expression

use crate::expr::Expr;
use crate::token_type::{Literal, TokenType};

pub fn print(expr: &Expr) -> String {
	// parameter takes a reference to an expression
    
	match expr {
		// pattern match to different variants of expression (Expr) enum
        Expr::Literal(token)  => match token.token_type() {
			TokenType::True | TokenType::False | TokenType::Nil => token.lexeme().to_string(),
			_ => print_literal(token.literal()),
		}
        Expr::Grouping(inner) => format!("(group {})", print(inner)),
        
		Expr::Unary { operator, right } => {
			format!("({} {})", operator.lexeme(), print(right))
		}

		// binary and logical shares similar form
		Expr::Binary { left, operator, right } | Expr::Logical { left, operator, right } => {
			format!("({} {} {})", operator.lexeme(), print(left), print(right))
		}

		// variable and assignment expressions
		Expr::Variable(name) => name.lexeme().to_string(),
		Expr::Assign {name, value} => format!("(= {} {})", name.lexeme(), print(value)),
		
		Expr::Stock(name) => format!("(stock {})", name.lexeme()),
		Expr::Price(name) => format!("(price {})", name.lexeme()),
		Expr::Revenue(token) | Expr::Profit(token) => token.lexeme().to_string(),

		Expr::Call { callee, paren: _, arguments } => {
			let mut out = format!("(call {})", print(callee));
			for arg in arguments {
				out.push(' ');
				out.push_str(&print(arg));
			}
			out.push(')');
			out
		}
    }
}

// helper function to convert raw primitive literal types to String
fn print_literal(literal: &Literal) -> String {
	match literal {
		Literal::Number(n) => format!("{n:?}"),	 // converts the number to a string
		Literal::Str(s)	   => s.clone(),		 // returns a cloned, owned String instance
		Literal::Nil  	   => "nil".to_string(), // return owned string "nil"
	}
}