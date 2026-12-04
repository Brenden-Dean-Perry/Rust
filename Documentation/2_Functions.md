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

## Expressions verse statements
- Expressions anything that returns a value.
- Statements are anything that do not return a value.

### Expression:
- Values: 5
- Booleans: true & false
- Functions that return a value: add(3, 4) -> 7
- Conditionals / Control Flow: if condition {value1} else {value2}
- ({code})

For example:

Rust does not allow use to declar variables outside of the main function. So this will not work
``` rust
fn main(){
    // Main program
}

let x = {
    // code
};
```

Instead you need to use const or static keyword for global variables declared outside of main:

``` rust
fn main(){
    // Main program
}


const x = {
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
        price * qty;
    }
}
```

You can also use expressions directly
``` rust
fn main(){
    println!("Value {}", add(3, 4));
}

fn add(value: i32, other: i32) -> i32{
    value + other;
}
```