# Data Types

## Primitive Data Types

Rust is a statically typed programming language.

### Type inference
If we do not declare a type, then the compiler will infer one for us even though it is strictly a statically typed language

The compiler figures out the exact type at compile time by looking at the value you assign and how you use the variable later in the code.

``` rust
let count = 5;        // Inferred as i32 by default
let price = 19.99;    // Inferred as f64 by default
let active = true;    // Inferred as bool
```

In day-to-day Rust, the idiomatic approach is to omit types on let bindings whenever the compiler can figure them out—similar to using var in C#—and only add them when required or when doing so makes complex code easier to read.

However, there are a few places where Rust requires you to declare the type explicitly:
- Function signatures. Parameter types and return types must always be declared so the function's contract is clear.
- Constants and statics. const and static items always require explicit type annotations.
- Ambiguous expressions. When a method can return multiple possible types (such as .parse() or .collect()), you have to specify which one you want.
- Empty collections or None. If you create a Vec::new() or assign None to an Option without immediately inserting a typed value, the compiler needs a hint to know what type it will eventually hold.

### Primary data types
1. int
2. float
3. bool
4. char
5. unit type

### 1. Integer
Rust has signed and unsigned types of different size.

Signed integers: i8, i16, i32, i64, i128
Unsigned integers: u8, u16, u32, u64, u128

i32 uses 32 bytes

``` rust
let x: i32 = -42; // Signed integer
let y: u64 = 100; // Unsigned integer
```

### 2. Float 

Represent numbers with a fractional part.

We only have two data types:
1. f32
2. f64

``` rust
let pi: f64 = 3.14;
```

### 3. Boolean

Represents true and false.

``` rust
let is_running: bool = true;

assert!(true && false, false); // And
assert!(true || false, true); // Or
assert!(!true == false);
```

#### Binary Operations
``` rust
println!("0011 And 0101 is {:04b}", 0b0011u32 & 0b0101);
println!("0011 OR 0101 is {:04b}", 0b0011u32 | 0b0101);
println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
println!("1 << 5 is {}", 1u32 << 5);
println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);
```
Output:
```
0011 And 0101 is 0001
0011 OR 0101 is 0111
0011 XOR 0101 is 0110
1 << 5 is 32
0x80 >> 2 is 0x20
```

### 4. Char

The character type representing a single unicode charater type.


``` rust
let letter: char = 'a'; // single quotes are used for chars
```

``` rust
use std::mem::size_of_val;

fn main(){
    let c1 = 'a';
    assert_eq!(size_of_value(&c1), 4); // Chars are big enough to hold all unicode symbol. It uses 4 bytes of memory per char.
    print!("Success")
}

```

### 5. unit type

In Rust, the unit type is written as () and represents the absence of a meaningful value. It is a zero-sized type (taking up 0 bytes of memory) with only one possible value, which is also written as ().

Conceptually, it is an empty tuple (a tuple with zero elements) and serves a role similar to void in languages like C, C++, or Java. Unlike void—which signifies the complete lack of a type—() is a real, concrete type in Rust's type system. <u> It is not the same as null!</u> 

``` rust
let x: () = ();

// Funtion that doesn't return a value technically returns a unit type implicitly
fn print_test() -> (){
    println!("Hello, World!")
}

assert_eq!(x, print_test());
```


``` rust
// This function is the same without the explict unit type return annotation.
fn print_test_without_annotation(){
    println!("Hello, World!")
}

assert_eq!((), print_test_without_annotation());
```

```rust
use std::mem::size_of_val;
fn main(){
    let unit: () = ();
    assert!(size_of_value(&unit) == 0) // unit type uses zero bytes
}
```

### Data type extras
#### Type annotation

``` rust
let v: u8 = 38_u8; // We can annotate a type directly on a value.
let v2: u16 = 38_u8 as u16; // We can also convert a type using the as keyword.
```

#### Type of
``` rust
let x: i32 = 5;
assert_eq!("u32".to_string(), typeof(&x)); // This will panic if not equal
// Note: we pass x as reference to avoid reallocation or borrowing.

fn type_of<T>(_: &T) -> String{
    format!("{}", std::any::type_name::<T>()) // i32
}
```

#### Data type max
``` rust
let x: i8 = i8::MAX; // = 127
let y: u8 = u8::MAX; // = 255
```

#### Safe add:
``` rust
let v1: u16 = 251_u16 + 8;
let v2: i16 = i16::checked_add(251, 8).unwrap(); // check_add safe adds two values with error handling. Unwrap retrives the result of the successful path.
```

#### Adding in different number formats:
```rust 
// decimal (with _ as delimitor) + hexadecimal + octal + binary number formats
let v = 1_024 + 0xff + 0o77 + 0X1111_1111; // 0X1111_1111; = 255 (binary)
assert!(v == 1597); // This works! You can add numbers of different number formats. 
```

## Compound Data Types

<u>Compount data types</u> are data types that are comprised of other types. 

Arrays, tuples, slices, and strings.

### 1. Array
A fixed size collection of elements of the same types allocated on the stack.

Since the size is known at compile time, arrays are allocated on the stack.

``` rust
let numbers: [i32; 5] = [1, 2, 3, 4, 5];
// [Data type; size of the array]
```

Warning! This is not allowed:
``` rust
let mix = [1, "test", 5];
```
To print all values we say:

``` rust 
fn main(){
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Numbers Array: {:?}", numbers);
}
```
Notes on printing elements:
- {}: Intended for end users and readable text. Built-in primitives (like numbers, booleans, and strings) implement Display, while custom structs and enums usually do not unless you implement it manually.
- {:?} Intended for debugging, logging, and inspecting internal structure. Many types—including collections, Option, Result, and custom structs
- {:#?} ("pretty-print") formats the debug output across multiple lines with indentation, which is helpful for deeply nested structs or large collections.

Array with strings:

``` rust
fn main(){
    let fruits: [&str; 3] = ["Apple", "Banana", "Orange"];
    // [Data type; size of the array]
    // & indicates an address (a reference) to a str
    println!("Fruits Array: {:?}", fruits);
    println!("Fruits Array 1st Element: {}", fruits[0]);
    println!("Fruits Array 2nd Element: {}", fruits[1]);
    println!("Fruits Array 3rd Element: {}", fruits[2]);
}
```

Output:
```
Fruits Array: ["Apple", "Banana", "Orange"]
Fruits Array 1st Element: Apple
Fruits Array 2nd Element: Banana
Fruits Array 3rd Element: Orange
```

Type inference example:
``` rust
let arr0 = [1, 2, 3]; // We can let the compiler infer the data type
let arr: [_; 3] = ['a', 'b', 'c']; // If we still want to declare the capacity, we can use this. The data type is left undeclared using an underscore, but the capacity of the array is still set to 3. 
```

#### Initializing to the same value at once

```rust
let list: [i32, 100] = [1; 100]; // [1 = value, 100 = the number elements]

assert!(list[0] == 1);
assert!(list[99] == 1);
assert!(list.len() == 100);

println!("Success!");
```

#### Using get method
```rust
let names: [String; 2] = [String::from("Sunfei"), "Sunface".to_string()];

// 'Get' returns an Option<T>, it's safer to use than raw index access (aka names[1]).
let name0 = match names.get(0) {
        Some(value) => value,
        None => {
            println!("Failed to get value at index 0!");
            return; // Exits early so `name0` is guaranteed to have a valid value below
        }
    };

println!("Success! Got: {}", name0);
```

### 2. Tuples

A ways to stored related pieces of information in a single variable.

A collection of values of different types grouped together as a single compound value (type composed of other types).

Stored as a fixed-size contigious block of memory on the stack.

```rust
let person: (String, i32, bool) = ("Alice".to_string(), 30, false);
println!("Human Tuple: {:?}", human);
```

You can also declare tuples with implied types:

``` rust
let my_tuple = ("Kratos", 23, true)
println!("Human Tuple: {:?}", my_tuple);
```

Despite the lack of data type declaration, this will still work!

We can also declare mutable variables within a tuple:

``` rust
let (mut x, y) = (1, 2);
x += 2; // This works
y = 4; // This fails since y is immutable!
```

#### Destructuring

``` rust 
let (x, y); // Declares two variables at once: x & y
(x, ..) = (3, 4); // Here we set x = 3 and ignore the other value in the tuple.
[.., y] = [1, 2]; // Here we have an array. We set y = 2 and ignore the first value.
```

#### Element Access
``` rust
let values: (i32, i32) = (4, 5);
let v: i32 = values.0 // Access tuple element at 0 index.
// values.1 would access the element at index 1.

println!("First element: {}, v");
```

```
First element: 4
```

### 3. Slices
Dynamically sized view into a contiguous region of memory.

Provides a way to borrow part of a collection without taking ownership of the entire collection. Can be created from arrats, vectors, Strings, and other collections implementing the deref trait.

``` rust
let number_slices: &[i32] = &[1, 2, 3, 4, 5];
```

``` rust
let animals: &[&str] = &["Lion", "Elephant", "Crocodile"];
```

``` rust
let book: &[&String] = &[&"IT".to_string(), "Harry Potter".to_string(), "ZEN".to_string()];
```

```rust
let arr: [i32; 3] = [1, 2, 3];
let s1: &[i32] = &arr[0..2]; // slice from index 0 to 2 (exclusive of 2). Note: must use a reference '&'
```

```rust
let s: &str = "hello, world"; // we cannot use str directly... We have to use &str
```

```rust 
let arr: [char; 3] = ['a', 'b', 'c'];
let slice: &[char] = &arr[..2]; // same a [0..2]. This is just shorthand for first 2 elements.

// Measures the fat pointer (of the array slice) itself (pointer + length = 8 + 8 = 16 bytes)
assert_eq!(std::mem::size_of_val(&slice), 16);

// Measures the actual 2 `char` elements pointed to by the slice (2 * 4 = 8 bytes)
assert_eq!(std::mem::size_of_val(slice), 8); 

// Measures the full 3-element array on the stack (3 * 4 = 12 bytes)
assert_eq!(std::mem::size_of_val(&arr), 12);
```

### 4. Strings vs String Slices (&str)

In Rust we have three types of strings:
 1. Strings - A string is a heap-allocated string type that owns its contents and is mutable.

2. String slices - Is an immutable sequence of UTF-8 bytes in memory, it does not own the underlying data and is immutable. Think of &str (aka a string slice) as a view on a sequence of characters stored in memory.

3. String literal - Is a sequence of charaters enclosed in double quotes. Is fixed size. It is stored in static storage meaning it is valid throughout the entire lifetime of the program. It is hardcoded into the executable and stored in read-only memory, meaning they are immutable.

#### String
- Strings are growable dynamically, hence they are mutable. 
- They are also owned string types. More on this when we discuss ownership.
- Allocated on the heap.


``` rust
let mut message: String = String::from("Hello, "); // String:: is a module (aka namespace). 
// You access elements in a module using :: rather than the dot operator.

message.push_str("world!") // This appends the string.
```
Output:
```
Hello, world!
```
Note: In order to change an element we must use the keyword "mut" to tell rust that the variable is mutable. Variables are immutable by default.

#### String slices (&str)

- &str indicates that this is note a string but a reference (address) to a string that is stored somewhere in your code.
- String slices are immutable.
- String slices are used to reference string literals or substrings of string objects without the need to copy or own the data. Hence they are good from memory efficiency.
- They have specific size and get a pointer allocated on the stack. Data may or may not live on the stack depending on how it is declared. Const strings live in neither the stack or heap. They live in a read-only data segment of memory (still on RAM). If the string slice points to a String object then the data is stored dynamically on the heap, the string slice simply points at it. In Rust, the actual string data never lives on the stack: only the heap or the read-only data segement.

Here we declare a string on the heap. And then create a string slice that has a pointer to the string on the heap.
``` rust
let string: String = String::from("Hello, World!");// string is a pointer to a string stored on the heap

let slice: &str = &string;// our slice uses a reference to string. So string still has ownership of the underlying data
println!("Slice value: {}", slice);
```

Assessing a specific range of the string slice:
``` rust
let string: String = String::from("Hello, World!"); 

let slice: &str = &string[0..5]; 
println!("Slice value: {}", slice);
```

```
Output:
Slice value: Hello
```
Note: First element (index=0) is inclusive, last element is exclusive(index=5).

Working with string literals:
``` rust
fn main(){
    let s: &str= "hello, world"; // string literal hard coded into the executable.
    // We can't use a str, but we can use &str (or a reference to a str)
}
```


``` rust
fn main(){
    let s: Box<str> = "hello, world".into(); // into method converts the data into the annotated type. Since we are using a Box<str> we are allocating the string literal on the heap
}
```

``` rust
fn main(){
    let s: &str = "hello, world";
    greetings(s) // we don't need to pass a reference to s (&s) since s is already the type we need
}

fn greetings(s: &str) {
    println!("{}", s)
}
```

Rust can implicitly convert a String reference into a string slice (&str)
```rust
fn main(){
    let mut s: String = "hello";
    greetings(&s) // pass a reference to a string even though the function asks for a string slice. The complier can implicitly convert between these two data types.

    s.clear(); // note: clear is not the same a drop. clear clears the underlying data from memory but does not free it. A string still exists with the prior capacity. it is simply empty.

    assert!(s.is_empty());
    assert_eq!(0, s.len());
    assert_eq!(5, s.capacity()) //  Original data: hello = 5 chars
}

fn greetings(s: &str) {
    println!("{}", s)
}
```

Replace:
``` rust
fn main(){
    let mut s: String = String::from("I like cats");
    let s1 = s.replace("cats", "dogs");

    assert_eq!(s1, "I like dogs");
    print!("Success!");
}
```

Concat: you can only concat a String with a &str (string slice).
``` rust
fn main(){
    let s1: String = String::from("hello,");
    let s2: String = Stirng::from("world!");

    // Option 1:
    let s3: String = s1 + s2.as_str(); // Converted s2 string to string slice

    // Option 2:
    // let s3: String = s1 + &s2; // Converted s2 string to string slice by passing reference to string
    assert_eq!(s3, "hello, world!");

    // println!("{}", s1); you can't call s1 here since s1 data is now owned by s3!
}
```
Iterating chars:
``` rust
fn main(){
    for c in "Hello, world".chars(){ // chars is a iterator (aka IEnumerable from C#)
        println!("{}",c);
    }
}
```