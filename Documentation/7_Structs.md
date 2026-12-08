# Structs

First let's look at a tuple:

```rust
let rect: (i32, i32) = (12, 23);
```

Tuple are a common and quick way to group and structure data in most programming languages. However, sometimes we want more defined structure with clear names of fields or functionality. For this we need a new data structure: the struct.

A <u>struct</u> is a data structure that allows you to group multiple fields together under one name.

A struct is a compound data type allowing values of different types to be grouped together in a named data structure. Similar to tuples, but each value has a name so values can be accessed through this name.

Structs have to be instanciated with data, think of it like the struct is the template of the instances you create.

```rust
struct Book{
    title: String,
    author: String,
    pages: u32,
    available: bool,
}
```

```rust
struct User{
    active: bool,
    username: String,
    email, String,
    sign_in_count: u64,
}
```

Structs enable you to create an instace of this object.

```rust
let user1: User = User{
    active: true,
    username: String::from("someusername"),
    email: String::from("someusername@m.com"),
    sign_in_count: 1,
}
```
If we want to be able to modify a struct we must denote that the instace of the struct is mutable.
```rust
let mut editable_user: User = User{ //Notice the mut keyword
    active: true,
    username: String::from("someusername"),
    email: String::from("some_username@m.com"),
    sign_in_count: 1,
}

// Update the email
editable_user.email = String::from("another_email@m.com")

println!("Email: {}", editable_user.email)
```
Output:
Email: another_email@m.com

## Struct construction from function

```rust
fn build_user(email: String, username: String) -> User{
    User{
        active: true,
        email,  // Field init shorthand
        username, // Field init shorthand
        sign_in_count: 1
    }
}

```
Note: Field init shorthand enables you to simplify your code and set values when variable names match the struct field names.

## Instance copy (aka Struct Update Syntax)

This feature enables you to easily copy a user and to set any property to a different value if you need to.
```rust 
let user2: User = User{
    email: String::from("another@m.com"),
    ..user1 // This copies all other properties from user 1
}
```

# Tuple structs
Allow you to create structs without any property name fields. Similar to a tuple.

Why might you do this? If you want the best of both worlds. If you only need a tuple, but you want to add functionaility to a tuple, then you can create a tuple struct and define an implementation.

``` rust
struct Color(i32, i32, i32);
let black: Color = Color(0,0,0);
let white: Color = Color(255, 255, 255);
```

## Unit-like struct

Have no fields but are used when you need a struct to implement a trait but you don't need to store data.

``` rust

struct AlwaysEqual;

let status: AlwaysEqual = AlwaysEqual;
```

## Methods
### Standard Methods
A method is a function that is associated with a particular type or struct.

Methods take parameters and returns a value, but defined as a member of a struct or enum.

They are called using dot notation (like accessing members of a struct).

Implement through an "impl" block

Example:
```rust
struct Rectangle{
    width: u32,
    height: u32,
}

impl Rectangle{ // We define an implementation on the type we want to implement for
    fn area(&self) -> u32{ // we define a method that takes a reference to itself which is an instance of the struct
        self.width * self.height
    }
}

fn main(){
    let rect1: Rectangle = Rectangle {width: 30, height: 50};

    assert_eq!(rect1.area(), 1500);

    println!("Success!");
}
```

### Associated Functions
Function that is associated with a struc or an enum, but doesn't take an instance as its first parameter.

We call it using the name of the type, not on an instance of it.

Often used as constructors for a struct or enum.

```rust
struct Rectangle{
    width: u32,
    height: u32,
}

impl Rectangle{
    fn new(width: u32, height: u32) -> Rectangle{
        Rectangle{
            width,
            height
        }
    }
}

fn main(){
    let rec1: Rectangle = Rectangle::new(5, 10);
}
```

Note: self will take the ownership of current struct instance, however, &self will borrow a reference from the instance.

```rust
struct TrafficLight{
    color: String,
}

impl TrafficLight{
    // Two ways of setting self
    //  pub fn show_state(self: &Self{
    //  pub fn show_state(&self){
    pub fn show_state(self: &Self){
        println!("the current state is {}", self.color);
    }

    pub fn change_state(&mut self){
        self.color = "green".to_string()
    }
}
```

```rust
struct TrafficLight{
    color: String,
}

impl TrafficLight{
    // Don't use 'TrafficLight' in fn signitures or body.
    pub fn new() -> Self{
        Self{
            color: String::from("red");
        }
    }

    pub fn get_state(&self) -> &str{
        &self.color
    }
}

fn main(){
    let light: TrafficLight::new();
    assert_eq!(light.get_state(), "red");

    println!("Success!");
}
```

We can also define methods on enums:
```rust
enum TrafficLightColor{
    Red,
    Yellow,
    Green
}

impl TrafficLightColor{
    fn color(&self) -> &str{
        match self{
            Self::Yellow => "yellow",
            Self::Red => "red",
            Self::Green => "green"
        }
    }
}

fn main(){
    let c: TrafficLightColor = TrafficLightColor::Yellow;

    assert_eq!(c.color(), "yellow");

    println!("{:}", c)
}
```

## Traits

Rust traits define shared behavior across different types, acting similarly to interfaces in other programming languages. Instead of relying on traditional class inheritance, Rust uses traits to group method signatures together so unrelated types can share common capabilities.

``` rust
pub struct Article {
    pub title: String,
    pub author: String,
}


// 1. Define the shared behavior
pub trait Summary {
    fn summarize(&self) -> String;
}

// 2. Implement the trait for a specific type
impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}
```

Traits can be easily shared and seperate implementations declared for each struct that implements that trait.

``` rust
trait Animal {
    fn sound(&self) -> String;
}

struct Sheep;
struct Cow;

impl Animal for Sheep{
    fn sound(&self) -> String{
        String::from("Maah")
    }
}

impl Animal for Cow{
    fn sound(&self) -> String{
        String::from("Mooh")
    }
}
```

### Derivable Trait

Traits that can be automatically implemented for a struct or enum by the Rust compiler.

Called derivable becuase they can be derived automatically.

Most common derivable traits:
- Debug: Allowing to output content via "{:?}"
- Clone: Enables type to be duplicated with "clone" method
- Copy: Enables type to be copied implicitly, without requiring explicit "clone()" method
- PartialEq: Enable comparison