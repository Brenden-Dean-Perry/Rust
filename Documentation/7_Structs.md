# Structs

First let's look at a tuple:

```rust
let rect: (i32, i32) = (12, 23);
```

Tuple are a common and quick way to group and structure data in most programming languages. However, sometimes we want more defined structure with clear names of fields or functionality. For this we need a new data structure: the struct.

A <u>struct</u> is a data structure that allows you to group multiple fields together under one name.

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

## Instance copy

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

## Traits & Implementations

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