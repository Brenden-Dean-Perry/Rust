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