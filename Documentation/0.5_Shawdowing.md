# Shawdowing

Shawdowing is declaring a new variable with the same name.

Shawdowing is allowed in Rust.

``` rust
let x = 5; // First declartion
let x = x + 1; // Redeclaration. First variable is shawdow by this declarion.
let x = x + 1; // You can keep doing this.
```

Shawdowing with scope
``` rust
let x = 5; // Value is 5
let x = x + 1; // Values is 6
{
    let x = x * 6 // value is 12
}
println!("{}", x); // prints 6
```
This shows that shawdowing respects the scope of the shawdow.

## Not Shawdowing
Note: Behind the scenes, shawdowing creates a new variable. It is not the same as reassigning a variable. For example:

``` rust
let x = 5;
x = 6; // will not compile becuase you cannot reassign an immutable variable. This is not shawdowing...
```

## Shawdowing Types

Shawdowing also works across different types.

```rust
let spaces = "    " // type: string
let spaces = spaces.len() // type: i32
```