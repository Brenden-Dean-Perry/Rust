# Style guide

Rust recommend style is snake case.

``` rust
fn do_somemthing(){
    // Logic
}
```

GLobal variables shoud be declared with upper snake case. For example:

``` rust
fn main(){
    // Logic
}

const _X: i32 = 5; // Upper snake case
```

## Variables

Naming conventions:

``` rust
const MAX_RETRIES = 4; // should be capitalized
let x = 3; // variables are lower case
let _y = 4; // use underscore for unused variables to suppress compiler warnings.
```

## Comments
### Single line:
```rust
// single line quote
```

### Multi-line:
``` rust
/*
Multi-line comments
Can also work
Using these tags
*/
```

### Documentation String Comments
``` rust
/// Divides two numbers and returns the result.
///
/// Use this when you need checked division that returns an error 
/// instead of panicking on a zero divisor.
///
/// # Examples
///
/// ```
/// use my_crate::safe_divide;
///
/// let result = safe_divide(10, 2).unwrap();
/// assert_eq!(result, 5);
/// ```
///
/// # Errors
///
/// Returns an `Err` if `denominator` is `0`.
pub fn safe_divide(numerator: i32, denominator: i32) -> Result<i32, &'static str> {
    if denominator == 0 {
        Err("Cannot divide by zero")
    } else {
        Ok(numerator / denominator)
    }
}
```
## Printing to Console

To print to the console we generally use the following macros provided by Rust:
```rust
println!("Hello, "); // prints to the text + a new line.
print!("world!"); // only prints
```

To print elements, we use string templates:
``` rust
x: i32 = 5;
y: i32 = 6;
println!("Value of x: {} and value of y: {}", x, y)
```

Output:
```
Value of x: 5 and value of y: 6
```

Notes on printing elements:
- {}: Intended for end users and readable text. Built-in primitives (like numbers, booleans, and strings) implement Display, while custom structs and enums usually do not unless you implement it manually.
- {:?} Intended for debugging, logging, and inspecting internal structure. Many types—including collections, Option, Result, and custom structs.
- {:#?} ("pretty-print") formats the debug output across multiple lines with indentation, which is helpful for deeply nested structs or large collections.
- {:.2} formates the output to print the value with two decimal places. Rust will automatically round the value.