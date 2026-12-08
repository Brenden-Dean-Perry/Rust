# Variables and Mutability

Ever variable in rust is immutable by default. If you want mutability, you must ask for it:

``` rust
let mut a: i32 = 5;
```

## Constant

Const and variables are not the same. Both are immutable, but variables can be declared as mutable. Constants can not. 

```rust 
let a = 5; // ok, immutable
let mut x = 5; // ok, mutable
const Y = 10;  // ok, immutable
const mut Z = 10; // ERROR, impossible
```

Note: Rust convention is to use capital letters for constants.

Constants can be declared in the global scope (outside of main).

Constants can be computed, as well:

```rust
const THREE_HOURS_IN_SECONDS = 3 * 60 * 60;
```