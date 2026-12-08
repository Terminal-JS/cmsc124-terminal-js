// [FILENAME]: native.rs
// [DESC]:     built-in native functions, registered in global environment

use std::rc::Rc;

use crate::environment::EnvRef;
use crate::store::Store;
use crate::value::{NativeFn, Value};

pub fn register(env: &EnvRef) {
    define_native(env, "stocks", 0, native_stocks);
    define_native(env, "stock_of", 1, native_stock_of);
    define_native(env, "update_stock", 2, native_update_stock);
}

fn define_native(
    env: &EnvRef,
    name: &str,
    arity: usize,
    func: fn(&mut Store, &[Value]) -> Result<Value, String>,
) {
    let native = Value::Native(Rc::new(NativeFn {
        name: name.to_string(),
        arity,
        func,
    }));
    env.borrow_mut().define(name, native);
}

fn native_stocks(store: &mut Store, _args: &[Value]) -> Result<Value, String> {
    if store.is_empty() {
        println!("[no products recorded]");
        return Ok(Value::Nil);
    }

    for (name, product) in store.sorted_products() {
        println!("{} {}", name, Value::Number(product.stock));
    }
    println!("[done printing]");
    Ok(Value::Nil)
}

fn native_stock_of(store: &mut Store, args: &[Value]) -> Result<Value, String> {
    let name = match &args[0] {
        Value::Str(s) => s,
        _ => return Err("Expected a string product name for stock_of.".to_string()),
    };

    match store.get(name) {
        Some(product) => Ok(Value::Number(product.stock)),
        None => Err("queried product not found".to_string()),
    }
}


fn native_update_stock(store: &mut Store, args: &[Value]) -> Result<Value, String> {
    let name = match &args[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("Expected a string product name for update_stock.".to_string()),
    };

    let new_stock = match &args[1] {
        Value::Number(n) => *n,
        _ => return Err("Expected a number stock value for update_stock.".to_string()),
    };

    if new_stock < 0.0 {
        return Err("Stock cannot be negative.".to_string());
    }

    match store.get_mut(&name) {
        Some(product) => {
            product.stock = new_stock;
            Ok(Value::Nil)
        }
        None => Err("queried product not found".to_string()),
    }
}