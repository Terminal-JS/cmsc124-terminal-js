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
| `64` | Bad command-line usage |
| `65` | Input rejected before execution started (lexical error, syntax error, unreadable file) |
| `70` | Program started and then hit a runtime error |

## File extension

`.suki`

This matches the `ext` field in the Lab test manifests used by the harness. 

## Lexical structure

### Keywords

| Keyword | Purpose |
|---|---|
| `var` | Declares a variable in the current scope |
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
| `=` | assignment | binary (name, value) | right | -1 (lowest) |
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
- Case-sensitive: yes (`a` and `A` are different names)
- Keywords are reserved and cannot be used as identifiers

### Comments

- Line comments: `//`
- Block comments: not supported in this language
- Nesting: not supported

## Whitespace and termination

- Whitespace is ignored outside of strings.
- Every declaration and statement ends with `;`.
- In the REPL, the final `;` of a line may be left off.
- Braces `{ }` group statements into a block. Parentheses group expressions.
- File mode parses the whole file before running anything.
- `--parse` and `--eval` keep their earlier rule: one expression per line.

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
program     -> declaration* EOF

declaration -> varDecl | productDecl | statement
varDecl     -> "var" IDENTIFIER ( "=" expression )? ";"
productDecl -> "product" IDENTIFIER "price" expression "stock" expression ";"

statement   -> showStmt | block | exprStmt
showStmt    -> "show" expression ";"
exprStmt    -> expression ";"
block       -> "{" declaration* "}"

expression  -> assignment
assignment  -> IDENTIFIER "=" assignment | logic_or
logic_or    -> logic_and ( "or" logic_and )*
logic_and   -> equality ( "and" equality )*
equality    -> comparison ( ( "!=" | "==" ) comparison )*
comparison  -> term ( ( ">" | ">=" | "<" | "<=" ) term )*
term        -> factor ( ( "-" | "+" ) factor )*
factor      -> unary ( ( "/" | "*" ) unary )*
unary       -> ( "!" | "-" ) unary | primary
primary     -> NUMBER | STRING | "true" | "false" | "nil" | IDENTIFIER
             | "stock" IDENTIFIER | "price" IDENTIFIER
             | "revenue" | "profit"
             | "(" expression ")"
```

## Parse output format

`--parse` prints the AST of each expression in prefix notation. Numbers print the way Rust prints an `f64` in debug form, so `2` appears as `2.0`.

```text
(+ 2.0 (* 3.0 4.0))
```

Grouping is printed as:

```text
(group (...))
```

unary expressions as:

```text
(- x)
```

and assignment, variables and product lookups as:

```text
(= a (= b 1.0))
a
(price Soda)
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
- `and` / `or` short-circuit and return the deciding operand itself (see below)

The operator rules live in `src/evaluator.rs` (the type checks) and `src/interpreter.rs` (the evaluation).

### Variables and scope 

| Decision | Rule |
|---|---|
| Paradigm | Imperative and dynamically typed. A program is a sequence of declarations and statements executed top to bottom. Expressions, including assignment, produce values. |
| Declaration | `var x;` or `var x = expr;` creates a binding in the **current** scope. |
| Mutability | Variables are mutable. `x = expr;` updates the **nearest existing** binding and never creates one. The value of an assignment expression is the assigned value. |
| Scope | Lexical and block-structured. The top level is the global scope, and every `{ }` creates a child scope inside the current one. |
| Lookup | Innermost scope first, then outward through the enclosing scopes. |
| Shadowing | An inner `var` with the same name hides the outer binding for the rest of that block. The outer binding is untouched and visible again when the block ends. |
| Redeclaration | Declaring a name that already exists in the **same** scope is a runtime error: `Variable 'x' already declared in this scope.` Declaring it in an inner scope is shadowing, not redeclaration. |
| Uninitialized variable | `var x;` binds `nil`. |
| Undefined name | Reading or assigning a name that is not bound anywhere is a **runtime error** with a line number (exit `70`). There is no separate static check. |
| Binding time | A name is bound when its `var` statement executes. Which binding a name refers to is decided at run time by walking the scope chain, so using a name before its `var` has run is an undefined-variable error. |
| Initializer order | The right side of `var x = expr;` is evaluated before `x` exists, so `{ var a = a + 1; }` reads the outer `a`. |
| Storage lifetime | A variable lives until its scope ends: the end of its block, or the end of the program for globals. Products live for the whole run (see below). |
| Scope restore | When a block ends, including when a runtime error stops it, the previous scope is restored. |

Products are not variables. `product Soda price 10 stock 5;` creates an entry in a store that is kept apart from the variable scopes:

- `price Soda` and `stock Soda` read it. A name that was never declared is a runtime error: `Unknown product 'Soda'.`
- Price and stock must be non-negative numbers (`Price cannot be negative.`, `Stock must be a number.` and so on). Both are checked before anything is stored.
- Declaring the same product twice is a runtime error: `Product 'Soda' already exists.`
- A product is not block scoped. One declared inside a block is still there after the block ends.
- `var Soda = 1;` and `product Soda ...` do not collide, because variables and products are separate namespaces.
- `revenue` and `profit` read the running totals. Nothing updates them until `sell`, `restock` and `expense` exist, so both are `0`.

### Output convention

- `show expr;` evaluates the expression and prints its value followed by a newline to stdout.
- In file mode, an expression statement such as `3 + 4;` or `a = 2;` is evaluated and its value is discarded.
- In the REPL, an expression statement prints its value. A declaration prints nothing.
- A program has no result value. A run that finishes without error exits `0`.
- Output printed before a runtime error stays printed; nothing after the error runs.

### Runtime errors

Runtime errors are raised only when a value is invalid for the operation being applied. Examples include:

- negating a string
- subtracting a number from a string
- comparing a number to a string
- dividing by zero
- reading or assigning an undefined variable
- redeclaring a variable in the same scope
- using an unknown product

A runtime error:

- prints to stderr
- includes the source line number
- uses exit code `70` in file mode
- stops the program at that point
- leaves the REPL alive so the user can continue entering statements, with its earlier variables intact

Example format:

```text
[line 3] Runtime error: Operands must be numbers.
```

REPL session showing that variables survive an error and that a block's scope is gone afterwards:

```text
> var a = 5
> a
5
> a = a + 1
6
> nope
[line 4] Runtime error: Undefined variable 'nope'.
> { var b = 1; show b; }
1
> b
[line 6] Runtime error: Undefined variable 'b'.
> a
6
```

## Control flow and functions

Logical operators return the operand value itself (e.g. `nil or "hello"` produces `"hello"`). `and` returns the left operand if it is falsey, otherwise the right one; `or` returns the left operand if it is truthy, otherwise the right one.

`check`, `else`, `while` and `return` are reserved keywords. Their statements are not implemented yet. Functions do not exist yet.

## Native functions


| Name | Arguments | Returns | Notes |
|---|---|---|---|
| `stocks` | `0` | `nil` | Prints sorted `name stock` lines (using `Value` display formatting) and `[done printing]`, or `[no products recorded]` if empty; prints, not composable; no persistence between runs |
| `stock_of` | `1` (`string`) | `number` | Returns current stock for a product name; runtime error (`queried product not found`) if missing; no persistence between runs |
| `update_stock` | `2` (`string`, `number`) | `nil` | Replaces product stock (**replaces, not adds**); rejects negative stock (`Stock cannot be negative.`) and missing products (`queried product not found`); no persistence between runs |

## Errors and diagnostics

All diagnostics are written to stderr in one of these forms:

```text
[line N] Error: MESSAGE                      lexical error (from the scanner)
[line N] Error at 'TOKEN': MESSAGE           syntax error at a token
[line N] Error at end: MESSAGE               syntax error at the end of the input
[line N] Runtime error: MESSAGE              runtime error
```

A real static error and a real runtime error:

```text
[line 2] Error at 'show': Expect ';' after value.
[line 3] Runtime error: Undefined variable 'b'.
```

The parser does not stop at the first mistake. After each syntax error it skips to the end of that statement and keeps going, so one run can report several errors. If there is any lexical or syntax error, nothing is executed.

| Failure | Exit code |
|---|---|
| lexical error (e.g. unexpected character, unterminated string) | 65 |
| syntax error (e.g. missing `;`, unclosed block, invalid assignment target) | 65 |
| unreadable file | 65 |
| runtime error (e.g. undefined variable, division by zero, redeclaration) | 70 |
| bad command-line usage | 64 |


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

```bash
curl -sSL https://raw.githubusercontent.com/WhiteLicorice/cmsc-124-harness/v1.1/run_tests.py -o run_tests.py
./build.sh
python3 run_tests.py tests/lab0
python3 run_tests.py tests/lab1
python3 run_tests.py tests/lab2
python3 run_tests.py tests/lab3
python3 run_tests.py tests/lab4
```

## Sample code

`examples/store_day.suki`: two customers at a sari-sari store, a running total, and a promo discount that exists only inside one block.

```
product Coke price 15 stock 24;
product Chips price 12 stock 30;
product Candy price 2 stock 100;

var total = 0;       // lives for the whole day (global scope)
var discount = 0;    // percent off, none by default

show "Customer 1";
{
  var coke = 2;
  var candy = 5;
  var bill = coke * price Coke + candy * price Candy;   // 30 + 10 = 40
  show bill;
  total = total + bill;      // no var: updates the global total
}

show "Customer 2 (promo: 25 percent off)";
{
  var discount = 25;         // shadows the global discount, only in here
  var chips = 3;
  var bill = chips * price Chips;                       // 36
  bill = bill - bill * discount / 100;                  // 36 - 9 = 27
  show bill;
  total = total + bill;
}

show "Total sales";
show total;                  // 67
show "Global discount unchanged";
show discount;               // 0
```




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
Customer 1
40
Customer 2 (promo: 25 percent off)
27
Total sales
67
Global discount unchanged
0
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