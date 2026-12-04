# Error Handling
In many cases, Rust requires you to acknowledge the possibility of an error and to take some action before your code will compile.

## Option & Result Types

Option<T> is an enum and is used when a value may not be present. Therefore, it will avoid the issues related to null references common in other programming languages.

Reproduced definitions:
``` rust
enum Option<T>{ // Defining the generic Option type
    Some(T), // Represents a value
    None, // Represents the absence of a value
}

enum Result<T, E>{ // Define the generic Result type
    Ok(T),  // Represents a value
    Err(E), // Represents an error
}
```

Usage example:
``` rust
fn divide(numerator: f64, denominator: f64) -> Option<f64>{
    if denominator == 0.0 {
        None
    } else {
        Some(numerator/denominator);
    }
}


let result = divide(10.0, 0.0);
match result {
    Some(x) => println!("Result: {}", x),
    None => println!("Cannot divide by Zero!"),
}
```
Output:
Cannot divide by Zero!

## Panic

You can trigger a panic in Rust explicitly using the panic! macro or implicitly through operations like out-of-bounds indexing and calling .unwrap() on None or Err.

``` rust
fn divide(numerator: i32, denominator: i32) -> i32 {
    if denominator == 0 {
        panic!("Cannot divide {} by zero!", numerator);
    }
    numerator / denominator
}

fn main() {
    println!("Result: {}", divide(10, 2)); // Prints: Result: 5
    println!("Result: {}", divide(10, 0)); // Panics and exits
}
```

### Catching a Panic

Note: This is for demo purposes. You should rarely, if ever, throw and catch panics. Perfer the option or result type for proper error handling.

``` rust
   let result = panic::catch_unwind(|| {
        println!("Executing code that might panic...");
        panic!("Something went wrong!");
    });

    match result {
        Ok(val) => println!("Succeeded with: {:?}", val),
        Err(err) => {
            // The panic payload is usually a &str or String
            if let Some(msg) = err.downcast_ref::<&str>() {
                println!("Caught panic (&str): {}", msg);
            } else if let Some(msg) = err.downcast_ref::<String>() {
                println!("Caught panic (String): {}", msg);
            } else {
                println!("Caught panic with unknown payload type");
            }
        }
    }
```
