# Data Types

## Primitive Data Types

Rust is a statically typed programming language.

### Primary data types
1. int
2. float
3. bool
4. char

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
```

### 4. Char

The character type representing a single unicode charater type.


``` rust
let letter: char = 'a';
```

## Compound Data Types

Arrays, tuples, slices, and strings (slice strings)

### 1. Array
A fixed size collection of elements of the same types allocated on the stack.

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

### 2. Tuples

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

### 3. Slices
Dynamically sized view into a contiguous region of memory.

``` rust
let number_slices: &[i32] = &[1, 2, 3, 4, 5];
```

``` rust
let animals: &[&str] = &["Lion", "Elephant", "Crocodile"];
```

``` rust
let book: &[&String] = &[&"IT".to_string(), "Harry Potter".to_string(), "ZEN".to_string()];
```

### 4. Strings vs String Slices (&str)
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
let string: String = String::from("Hello, World!");
let slice: &str = &string;
println!("Slice value: {}", slice);

```

Assessing a specific range of the string slice:
``` rust
let string: String = String::from("Hello, World!");
// 
let slice: &str = &string[0..5];
println!("Slice value: {}", slice);

```

```
Output:
Slice value: Hello
```
Note: First element (index=0) is inclusive, last element is exclusive(index=5).
