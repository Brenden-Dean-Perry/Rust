# Functions
## Entry point function
``` rust
fn main(){
    // Program goes here
}
```

Functions should us snake case for formating.

## Hoisting

Functions are hoisted. Just like Javascript. Therefore, functions can be called from anywhere. You don't need to list functions top to bottom in order of call.

## Parameters

``` rust
fn print(value: i32){
    println!("Value: {}", value);
}

fn compute(value: i32) -> i32{
    value + 1; 
}
// Note: there is no return keyworked in rust. The last line of a function is evaluated for return. This is a unique feature of rust.

// As a reminder, &str is a string slice. A reference to a string. 
fn hello_message(message: &str){
    println!("Hello {}", message);
}
```

## Returning Values from a function

Rust has a standard return keyword. But it is not the only way to return a value from a function as we will see soon...
``` rust
fn get_value() -> i32{ // notices that we must declare the return type of a function.
    return 42; 
}
```

## Expressions verse statements
- Expressions anything that returns a value.

```rust 
x + 2 // expression. Notice the missing ";"
```

- Statements are anything that do not return a value.

```rust
let x: i32 = 5; // statments end in ";"
```


### Expression:
- Values: 5
- Booleans: true & false
- Functions that return a value: add(3, 4) -> 7
- Conditionals / Control Flow: if condition {value1} else {value2}
- ({code})

Note: Rust does not allow use to declare variables outside of the main function. Instead you need to use const or static keyword for global variables declared outside of main (see below):

``` rust
fn main(){
    // Main program
}


const x = { // const or static. Not let.
    // code
};
```

For variables declared within the program, you can still use let:

``` rust
fn main(){
    // Logic 
    println!("Starting program...");

    let x: i32 {
        let price: i32 = 5;
        let qty: i32 = 10;
        price * qty // the return value expression does not end in ";". 
    }
}
```

You can also use expressions directly to return values within functions without the need for the return keyword:
``` rust
fn main(){
    println!("Value {}", add(3, 4));
}

fn add(value: i32, other: i32) -> i32{
    value + other // again this doesn't end in a ";" since this is the return value
}
```

Another example:
```rust 
// This function returns the unit type since the inner scope doesn't return a value. It only has a statement.
let z: () = {
    x + 2; // statement since it ends in ";"
}

// This function does return a value becuase the inner scope has an expression that evaluates to a value.
let z: i32 = {
    x + 2 // expression since no ";"
}

let z: i32 {
    let mut x = 1;
    x += 2;
    x // return expression of x
}

```

## Diverging fucnctions
Diverging functions never return to the caller. E.g., the function panics, loops forever, or quits the program.

``` rust 
// this is a divergent function that never returns to th caller. We can annotate this with the bang (!) operator.
fn never_return -> ! {
    panic!() // panic macro immediately panics and exit the program
}

// other macros enabling methods to not return to the caller

fn not_implemented() -> ! {
    unimplemented!()
}

fn not_implemented_2() -> ! {
    todo!()
}
```