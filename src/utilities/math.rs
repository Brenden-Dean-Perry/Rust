#![allow(dead_code)] // Allow unused functions within this module

/// Adds two integers and returns the result.
/// 
/// # Examples
/// 
/// ```
/// let result = my_example_project::utilities::math::add(2, 3);
/// assert_eq!(result, 5);
/// ```
fn add(a: i32, b: i32) -> i32 { // Private function to add two integers
    // Implementation of add function
    return a + b;
}

/// Subtracts the second integer from the first and returns the result.
/// 
/// # Examples
/// 
/// ```
/// let result = my_example_project::utilities::math::subtract(5, 3);
/// assert_eq!(result, 2);
/// ```
fn subtract(a: i32, b: i32) -> i32 { // Private function to subtract two integers
    return a - b;
}

/// Demonstrates the usage of add and subtract functions.
/// 
/// # Examples
/// 
/// ```
/// let result = my_example_project::utilities::math::use_example();
/// assert_eq!(result, 7);
/// ```
fn use_example() -> i32 { // Private function to demonstrate usage of add and subtract
    let sum = add(2, 3);
    let difference = subtract(5, 3);
    return sum + difference;
}