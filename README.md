# SukiScript

## Creators

- [Seth Leander L. Caballero] &nbsp;&nbsp;- Sesilyo
- [Justin B. Lauricio] &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;- llaollao902

## Overview

SukiScript is a domain-specific language (DSL) for describing the daily operations of a sari-sari store. It lets an owner define products, record sales and restocking, monitor inventory, record expenses, and produce a simple profit report.

The name uses suki, a familiar Filipino word for a regular customer, while the language itself uses English keywords for clear, consistent syntax.

## Host language and build

- Host language: Rust
- Version metadata: 0.1.0
- Build: `./build.sh`
- Release binary: `./target/release/cmsc124-terminal-js`

## Running it


| Command | What it does |
|---|---|
| `./run <file>` | Executes a program. This is the Lab 4 path; in current Lab 3 it is not used for expression evaluation. |
| `./run --tokenize <file>` | Prints the token stream for the file. |
| `./run --tokenize` | Starts the interactive tokenizer prompt. |
| `./run --parse <file>` | Prints the parsed AST of each expression in the file. |
| `./run --parse` | Starts the interactive expression parser. |
| `./run --eval <file>` | Evaluates each expression in the file and prints its value, one per line. |
| `./run --eval` | Starts the REPL and prints evaluated values. |
| `./run` | Starts the REPL in the standard interactive mode used by the project. |

| Code | Meaning |
|---|---|
| `0` | Clean run |
| `65` | Input rejected before execution started (lexical error, syntax error, unreadable file, bad usage) |
| `70` | Program started and then hit a runtime error |

## File extension

`.suki`

This matches the `ext` field in the Lab test manifests used by the harness, including `tests/lab3/manifest.json`.

## Lexical structure

### Keywords

| Keyword | Purpose |
|---|---|
| `product` | Declares an item sold by the store |
| `price` | Introduces a product's selling price |
| `stock` | Refers to a product's available quantity |
| `sell` | Records a product sale |
| `quantity` | Introduces the number of units involved |
| `restock` | Adds units to an existing product's stock |
| `expense` | Records an operating expense |
| `cost` | Introduces a monetary cost |
| `calculate` | Computes a derived total |
| `revenue` | Refers to total income from sales |
| `profit` | Refers to revenue minus costs and expenses |
| `show` | Prints a value or message |
| `check` | Starts a conditional block |
| `else` | Starts an alternative conditional branch |
| `true` | Boolean literal |
| `false` | Boolean literal |
| `nil` | Nil literal |
| `while` | Starts a loop block while a condition evaluates to true |
| `and` | Logical AND operator |
| `or` | Logical OR operator |
| `return` | Exits a function block with an optional return value |


### Operators
| Operator | Category | Operands | Associativity | Precedence |
|---|---|---|---|---|
| or | logical | binary | left | 0 |
| and | logical | binary | left | 1 |
| `<` | comparison | binary | left | 2 |
| `<=` | comparison | binary | left | 2 |
| `>` | comparison | binary | left | 2 |
| `>=` | comparison | binary | left | 2 |
| `==` | comparison | binary | left | 2 |
| `!=` | comparison | binary | left | 2 |
| `+` | arithmetic | binary | left | 3 |
| `-` | arithmetic | binary | left | 3 |
| `*` | arithmetic | binary | left | 4 |
| `/` | arithmetic | binary | left | 4 |
| `!` | logical negation | unary | right | 5 |
| `-` | arithmetic negation | unary | right | 5 |

### Literals

| Kind | Syntax | Produces |
|---|---|---|
| number | `42`, `3.14` | `f64` runtime value |
| string | `"hello"` | `String` runtime value |
| boolean | `true`, `false` | `bool` runtime value |
| nil | `nil` | `Nil` runtime value |

### Identifiers

- Start characters: letters and `_`
- Continue characters: letters, digits, and `_`
- Case-sensitive: yes
- Keywords are reserved and cannot be used as identifiers

### Comments

- Line comments: `//`
- Block comments: not supported in this language
- Nesting: not supported

## Whitespace and termination

- Whitespace is ignored outside of strings.
- Expressions are evaluated one at a time in file mode.
- Parentheses are the grouping delimiters.
- The parser stops at the end of the current expression line.

## Token output format

The scanner prints one token per line in the form:

```text
Token(type=NUMBER, lexeme=42, literal=42, line=1)
```

The fields are:
- `type`: token category such as `NUMBER`, `PLUS`, `STRING`, or `IDENTIFIER`
- `lexeme`: the exact source text that produced the token
- `literal`: the parsed runtime value, when one exists
- `line`: the source line number

## Grammar

```
program       -> declaration* EOF
declaration   -> funDecl | varDecl | productDecl | statement
varDecl       -> "var" IDENTIFIER ( "=" expression )? ";"
funDecl       -> "fun" IDENTIFIER "(" parameters? ")" block
parameters    -> IDENTIFIER ( "," IDENTIFIER )*
productDecl   -> "product" IDENTIFIER "price" expression "stock" expression ";"

statement     -> returnStmt | showStmt | whileStmt | checkStmt | block | exprStmt
returnStmt    -> "return" expression? ";"
showStmt      -> "show" expression ";"
whileStmt     -> "while" expression block
checkStmt     -> "check" expression block ( "else" block )?
block         -> "{" declaration* "}"
exprStmt      -> expression ";"

expression    -> assignment
assignment    -> IDENTIFIER "=" assignment | logic_or
logic_or      -> logic_and ( "or" logic_and )*
logic_and     -> equality ( "and" equality )*
equality      -> comparison ( ( "!=" | "==" ) comparison )*
comparison    -> term ( ( ">" | ">=" | "<" | "<=" ) term )*
term          -> factor ( ( "-" | "+" ) factor )*
factor        -> unary ( ( "/" | "*" ) unary )*
unary         -> ( "!" | "-" ) unary | call
call          -> primary ( "(" arguments? ")" )*
arguments     -> expression ( "," expression )*
primary       -> NUMBER | STRING | "true" | "false" | "nil"
               | IDENTIFIER
               | "stock" IDENTIFIER | "price" IDENTIFIER
               | "revenue" | "profit"
               | "(" expression ")"
```

## Parse output format

The parser prints the AST with prefix notation. The implementation in `print_ast.rs` produces output like:

```text
(+ 2 (* 3 4))
```

Grouping is printed as:

```text
(group (...))
```

and unary expressions are printed as:

```text
(- x)
```

## Semantics

### Values and types

A runtime value is stored in a Rust tagged union:

```rust
enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Nil,
}
```

This is the right fit for a dynamically typed language because the evaluator always receives a value in one uniform type and then checks which case it is at runtime. Rust's pattern matching makes this explicit and prevents forgetting a case.

All numbers are stored as 64-bit floating-point values (`f64`).

### Value printing

The evaluator prints values in a consistent format:

- Numbers: integer-like values print without a trailing `.0`; decimals print normally.
  - Example: `5` prints as `5`, `3.14` prints as `3.14`
- Nil: prints as `nil`
- Strings: print without surrounding quotes.
  - Example: `"hello"` prints as `hello`

This matches the implementation in `src/value.rs` and the Lab 3 harness expectations.

### Truthiness

We use the Lox-style rule:

- `false` is falsey
- `nil` is falsey
- every other value is truthy

Examples:

- `!true` -> `false`
- `!false` -> `true`
- `!nil` -> `true`
- `!0` -> `false`
- `!"hello"` -> `false`

This is the rule implemented by `Value::is_truthy()` in `src/value.rs`.

### Operator semantics

- `+` on two numbers adds them
- `+` on two strings concatenates them
- `+` on mixed types is a runtime error
- `-`, `*`, and `/` require numeric operands on both sides
- `/` by zero is a runtime error
- `<`, `<=`, `>`, and `>=` require numbers and return booleans
- `==` and `!=` work across any pair of values and return booleans
- unary `-` requires a number
- unary `!` applies the truthiness rule to its operand

These rules are implemented in `src/evaluator.rs`.

### Runtime errors

Runtime errors are raised only when a value is invalid for the operator being applied. Examples include:

- negating a string
- subtracting a number from a string
- comparing a number to a string
- dividing by zero

A runtime error:

- prints to stderr
- includes the source line number
- uses exit code `70` in file mode
- leaves the REPL alive so the user can continue entering expressions

Example format:

```text
[line 3] Runtime error: Operands must be numbers.
```

## Control flow and functions
Logical operators return: the operand value itself (e.g. `nil or "hello"` produces `"hello"`)

## Native functions


| Name | Arguments | Returns | Notes |
|---|---|---|---|
| `stocks` | `0` | `nil` | Prints sorted `name stock` lines (using `Value` display formatting) and `[done printing]`, or `[no products recorded]` if empty; prints, not composable; no persistence between runs |
| `stock_of` | `1` (`string`) | `number` | Returns current stock for a product name; runtime error (`queried product not found`) if missing; no persistence between runs |
| `update_stock` | `2` (`string`, `number`) | `nil` | Replaces product stock (**replaces, not adds**); rejects negative stock (`Stock cannot be negative.`) and missing products (`queried product not found`); no persistence between runs |

## Errors and diagnostics

Message format:

```text
[line 2] Error at `fun`: Expect expression.
[line 4] Runtime error: queried product not found
```

|                 Failure                           | Exit code |
|                     ---                           |   ---     |
| unterminated string/invalid character             |     65    |
| missing semicolon/unexpected token                |     65    |
| undefined variable/arity mismatch/missing product |     70    |


## Testing conventions

| Folder | Activity | Mode | Flag |
|---|---|---|---|
| tests/lab1 | Scanner | sidecar | `--tokenize` |
| tests/lab2 | Parser | sidecar | `--parse` |
| tests/lab3 | Evaluator | inline | `--eval` |
| tests/lab4 | Context | inline | none |
| tests/lab5 | Functions | inline | none |


```text
tests/lab5/natives/stock-natives.suki
tests/lab5/natives/stocks-empty.suki
tests/lab5/natives/native-values.suki
tests/lab5/natives/stock-of-missing.suki
tests/lab5/natives/update-missing.suki
tests/lab5/natives/stocks-too-many.suki
tests/lab5/natives/update-too-few.suki
tests/lab5/natives/update-wrong-type.suki
tests/lab5/natives/update-negative.suki
```

Run locally with:

```bash
curl -sSL https://raw.githubusercontent.com/WhiteLicorice/cmsc-124-harness/v1.1/run_tests.py -o run_tests.py
./build.sh
python3 run_tests.py tests/lab1
```

## Sample code

```suki
// sari-sari store simulation (daily inventory check)

product pancit_canton price 15 stock 20;
product skyflakes price 9 stock 30;
product niskape price 10 stock 10;

var revenue_today = 0;

fun make_restock_guard(threshold, target_stock) {
    fun ensure_level(item) {
        var current = stock_of(item);
        check current < threshold {
            update_stock(item, target_stock);
            return true;
        }
        return false;
    }
    return ensure_level;
}

fun record_sale(item, unit_price, qty) {
    var current = stock_of(item);
    update_stock(item, current - qty);
    revenue_today = revenue_today + (unit_price * qty);
}

var keep_stocked = make_restock_guard(10, 25);

show "+--- CURRENT INVENTORY ---+";
stocks();




// morning rush hour: sell 1 pack of pancit_canton per customer (4 total)
var customer = 1;
while customer <= 4 {
    record_sale("pancit_canton", 15, 1);
    customer = customer + 1;
}

record_sale("skyflakes", 9, 12);
record_sale("niskape", 10, 3);




// audit inventory & top up anything below threshold
show "+--- RESTOCK AUDIT ---+";
show keep_stocked("niskape");       // true (was 7, updated to 25)
show keep_stocked("pancit_canton"); // false (at 16 >= 10)

show "+--- CLOSE INVENTORY ---+";
stocks();
show revenue_today;
```

Output
```text
+--- CURRENT INVENTORY ---+
niskape 10
pancit_canton 20
skyflakes 30
[done printing]
+--- RESTOCK AUDIT ---+
true
false
+--- CLOSE INVENTORY ---+
niskape 25
pancit_canton 16
skyflakes 18
[done printing]
198
```
Run the showcase script from the repository root with:
```bash
./run examples/example0.suki
```

## Design rationale

- Keeping product inventory in `Store` separate from lexical variable scopes prevents accidental shadowing between store items and local variables while letting `stocks()` sort keys deterministically so output never depends on `HashMap` iteration order.
- Storing native functions as `Value::Native(Rc<NativeFn>)` with a shared arity before branching lets user-defined and native calls share argument validation while keeping call-depth tracking scoped to interpreted frames.
- Having `update_stock` replace rather than add makes target-level adjustments explicit and avoids ambiguity with `restock` when setting exact counts.

## Known limitations

- `update_stock()` replaces the product's stock directly rather than adding to it: use `restock()` if additive restocking is desired.
- `stocks()` writes directly to standard output and returns `nil`, so its printed output cannot be captured or composed inside expressions.
- Store products and updated stock counts exist only in memory during a single run and **do not persist** across runs.
- `NaN` numeric values in stock/price checks can by-pass checking if it's less than `0.0` (`< 0.0`) comparisons if produced by floating-point expressions.

| **Listed in `README.md`, not implemented in `parser.rs`** |
| :--- |
| `sell`, `restock`, `expense`, and `calculate` appear in `README.md`'s `statement` rule (and in `is_statement_start()`), but `Parser::statement()` does not parse them (they fall through to `expression_stmt()`) |
| In `primary`, `README.md` didn't show `IDENTIFIER` (variable lookup) or `call` (`primary ( "(" arguments? ")" )*`), even though `parser.rs` parses both (`Expr::Variable` and `call()` / `finish_call()`) |


## Change log


| Activity | What changed in the language |
|---|---|
| Lab 1 | added lexical scanner, token format, and `sysexits` exit codes (`65`, ` 70`) |
| Lab 2 | added a recursively descending parser, AST formatting, and operator precedence |
| Lab 3 | added expression evaluation, truthiness, `Value` formatting, and runtime errors |
| Lab 4 | added statements, block, lexical scoping, control flow (`check`, `while`), and store/accounting constructs |
| Lab 5 | added `fun` declarations, `return` unwinding, closures, call-depth, and `stocks`, `stock_of`, and `update_stock` native functions |