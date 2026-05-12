# Rust Traits Tutorial

Traits define shared behavior in Rust. They let you describe what a type can do without requiring every type to have the same data layout. This is one of Rust's most important tools for building reusable, testable, and expressive code.

## Key Concepts

1. **Trait definitions**
   - A trait is a set of method signatures.
   - Types implement traits with `impl TraitName for TypeName`.
   - Traits can include default method implementations.

2. **Trait bounds**
   - Generic functions can require capabilities with `T: TraitName`.
   - Multiple requirements can be combined, such as `T: Display + Debug`.
   - `where` clauses keep complex bounds readable.

3. **Trait objects**
   - `dyn Trait` enables dynamic dispatch.
   - Useful when a collection must hold different concrete types that share behavior.
   - Usually stored behind a pointer such as `Box<dyn Trait>` or `&dyn Trait`.

4. **Associated types**
   - Traits can name placeholder types with `type Item;`.
   - Implementors choose the concrete associated type.
   - This pattern appears in important standard-library traits such as `Iterator`.

## When to Use Traits

Use traits when:
- Several types should expose the same behavior.
- A function should accept any type with a required capability.
- You want to write generic code without giving up type safety.
- You need a stable interface that hides implementation details.

Avoid traits when:
- Only one type will ever use the behavior.
- A simple function or enum would communicate the design more clearly.
- The abstraction does not remove real duplication or clarify intent.

## Basic Trait Definition

```rust
trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        format!("Preview: {}", self.summarize())
    }
}

struct BlogPost {
    title: String,
    author: String,
}

impl Summary for BlogPost {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}
```

`summarize` must be implemented by each type. `preview` has a default implementation, so implementors get it automatically unless they override it.

## Trait Bounds

```rust
use std::fmt::{Debug, Display};

fn print_named_estimate<T>(item: &T)
where
    T: Estimate + Display + Debug,
{
    println!("{} takes {} minutes", item, item.estimate_minutes());
    println!("Debug view: {:?}", item);
}
```

This function accepts any type that implements all three required traits. The compiler checks those requirements at compile time.

## Static Dispatch vs Dynamic Dispatch

Most generic trait-bound code uses static dispatch:

```rust
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}
```

Rust generates concrete versions of this function for the types you call it with. That connects directly to the monomorphization tutorial in this repository.

Trait objects use dynamic dispatch:

```rust
fn render_page(components: &[Box<dyn Render>]) {
    for component in components {
        println!("{}", component.render());
    }
}
```

Here the exact concrete type can differ per item. Rust stores enough information to call the right implementation at runtime.

## Associated Types

Associated types let a trait define a relationship between behavior and an output type:

```rust
trait CollectOne {
    type Item;

    fn collect_one(&mut self) -> Option<Self::Item>;
}
```

Each implementation chooses one `Item` type. This is different from a generic trait parameter because callers do not need to specify the item type every time they use the trait.

## Running the Examples

```bash
cd traits

# Run the main walkthrough
cargo run

# Run individual examples
cargo run --example basic_traits
cargo run --example trait_bounds
cargo run --example trait_objects
cargo run --example associated_types
```

## Example Files

1. `src/main.rs` - A compact walkthrough of trait definitions, implementations, and default methods.
2. `examples/basic_traits.rs` - Basic trait implementation with required and default methods.
3. `examples/trait_bounds.rs` - Generic functions constrained by one or more traits.
4. `examples/trait_objects.rs` - Dynamic dispatch with `Box<dyn Trait>`.
5. `examples/associated_types.rs` - Associated types and generic code over trait outputs.
