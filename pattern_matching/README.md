# Rust Pattern Matching Tutorial

Pattern matching lets Rust compare a value against a set of patterns and run
the code for the first pattern that fits. It is most often used with `match`,
but the same pattern syntax also appears in `if let`, `while let`, `let`
bindings, function parameters, and `for` loops.

This tutorial covers:

1. Matching enum variants
2. Destructuring tuples, structs, and nested values
3. Range patterns and match guards
4. `if let` and `while let` for concise single-pattern logic
5. Choosing `_` or named bindings for catch-all cases

## Why Pattern Matching Matters

Rust enums can carry data, so matching is more than a switch statement. A
`match` can both choose a branch and pull useful values out of the matched data.
The compiler also checks that every possible case is handled, which makes
matches a good fit for state machines, command handling, parsers, and error
handling.

```rust
enum Status {
    Waiting,
    Running { percent: u8 },
    Failed(String),
    Finished,
}

fn describe(status: Status) {
    match status {
        Status::Waiting => println!("not started"),
        Status::Running { percent } => println!("running: {percent}%"),
        Status::Failed(reason) => println!("failed: {reason}"),
        Status::Finished => println!("done"),
    }
}
```

## Key Concepts

### 1. Exhaustive `match`

Every `match` must cover all possible values. For enums, that means every
variant must be handled unless a catch-all pattern such as `_` is used.

```rust
let value = Some(3);

match value {
    Some(number) => println!("got {number}"),
    None => println!("nothing there"),
}
```

Prefer explicit branches when each case has a meaningful behavior. Use `_` for
cases where the exact value does not matter.

### 2. Destructuring

Patterns can unpack values while matching them.

```rust
struct Point {
    x: i32,
    y: i32,
}

let point = Point { x: 0, y: 5 };

match point {
    Point { x: 0, y } => println!("on the y axis at {y}"),
    Point { x, y: 0 } => println!("on the x axis at {x}"),
    Point { x, y } => println!("at ({x}, {y})"),
}
```

The same idea works for tuples, arrays, enum variants, and nested combinations
of those types.

### 3. Ranges and Guards

Range patterns are useful for numbers and characters. Guards add an extra
boolean condition to a pattern.

```rust
let score = 87;

match score {
    value if value < 0 => println!("invalid"),
    0..=59 => println!("needs practice"),
    60..=79 => println!("passing"),
    80..=100 => println!("strong"),
    _ => println!("invalid"),
}
```

Guards are checked after the pattern matches. They are helpful when a condition
depends on another variable or when a plain range cannot express the rule.

### 4. `if let`

Use `if let` when you care about one pattern and want to ignore the rest.

```rust
let maybe_name = Some("Ferris");

if let Some(name) = maybe_name {
    println!("hello, {name}");
}
```

This is equivalent to a `match` with one useful branch and `_ => {}` for all
other cases.

### 5. `while let`

Use `while let` when you want to keep looping as long as a pattern continues to
match.

```rust
let mut stack = vec![1, 2, 3];

while let Some(value) = stack.pop() {
    println!("popped {value}");
}
```

## Examples

This directory contains these runnable examples:

1. `src/main.rs` - Matching enum variants, destructuring command data, and
   `if let`
2. `examples/destructuring.rs` - Tuple, struct, nested enum, and `@` binding
   patterns
3. `examples/match_guards.rs` - Range patterns and match guards
4. `examples/if_while_let.rs` - Concise single-pattern control flow

## Running the Examples

```bash
cd pattern_matching

# Run the main tutorial example
cargo run

# Run focused examples
cargo run --example destructuring
cargo run --example match_guards
cargo run --example if_while_let
```

## Common Patterns

### Return Values From a Match

`match` is an expression, so each branch can produce a value.

```rust
let label = match Some(2) {
    Some(1) => "one",
    Some(2) => "two",
    Some(_) => "many",
    None => "none",
};
```

### Ignore Values Intentionally

Use `_` when a value should be ignored. Use a name when the branch needs the
value.

```rust
match (true, 12) {
    (true, count) => println!("enabled with count {count}"),
    (false, _) => println!("disabled"),
}
```

### Bind and Test With `@`

The `@` operator lets you keep the matched value while also testing it.

```rust
let status = 503;

match status {
    code @ 500..=599 => println!("server error: {code}"),
    code => println!("other status: {code}"),
}
```
