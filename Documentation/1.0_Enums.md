# Enums

An Enum is a versatile tool used to represent a type that can take on one of several possible variants.

We can only access one variant of an enum at a time.

Enums in Rust can hold information using tuples. Especially useful when using the pattern matching.

``` rust
enum IpAddressKind {
    V4,
    V6
}

let four: IpAddressKind = IpAddressKind::V4;
let six: IpAddressKind = IpAddressKind::V6;
```

Setting the enumeration
```rust
// We are able to set custom enum values like must other languages. By default, rust will select values if not provided.
enum Number{
    Zero = 10, 
    One = 11,
    Two = 12
}
```

## Not your standard Enum
The biggest difference is that Rust enums are full algebraic data types (tagged unions) that can hold distinct data inside each variant, whereas enums in most traditional languages (like C, C++, C#, Go, or TypeScript) are simply named integer or string constants.

In languages like C#, Java, or TypeScript, an enum is basically a restricted list of labels mapped to numbers. In Rust, an enum lets you define a type that can be one of several completely different shapes at runtime.

For example, you can define an enum with data types. Unlike some other programming languages in which enums are only integers or string constants.

```rust
enum IpAddress{
    V4(String),
    V6(String),
}

let home: IpAddress = IpAddress::V4(String::from("127.0.0.1"));
let loopback: IpAddress = IpAddress::V4(String::from("::1"));
```

### Key Differences (continued...)

• <b>Able to carry heterogeneous data.</b> Each variant in a Rust enum can store different types and amounts of data—or no data at all. For example, one variant can act like a unit, another like a tuple, and another like a full struct:

```rust
enum Message {
    Quit,                       // No data
    Move { x: i32, y: i32 },    // Named fields (like a struct)
    Write(String),              // Single String
    ChangeColor(u8, u8, u8),    // Three numbers
}
```

In C# or C++, modeling this requires creating a base class/interface with four separate subclasses, or creating a struct with a Type enum field alongside several nullable fields that might hold invalid combinations.

- <b>Eliminating invalid states.</b> Because each variant encapsulates only the data relevant to that specific state, it is impossible to construct a Quit message that accidentally carries x and y coordinates.
- <b>Exhaustive pattern matching. </b>When you handle a Rust enum using a match expression, the compiler forces you to account for every single variant. If you add a new variant to the enum later, your code won't compile until you handle that new case everywhere it's used.
- <b> Methods and traits.</b> Just like structs, Rust enums can have impl blocks to define methods and implement traits.
- <b> Built-in error and null handling.</b> Rust doesn't have null or exceptions. Instead, it uses two standard library enums—Option<T> (Some(T) or None) and Result<T, E> (Ok(T) or Err(E))—forcing you to explicitly unwrap or handle missing values and errors at compile time.

#### Side-by-Side Comparison

| Feature | Rust Enums | Traditional Enums (C, C#, Go, TS) |
|---|---|---|
| Underlying concept | Tagged union / Sum type | Named constant (usually `int` or `string`) |
| Variant payloads | Different data types per variant | Same underlying primitive value |
| Compiler checks | Exhaustive `match` enforcement | Often allows unhandled cases or arbitrary casts |
| Behavior / Methods | Full `impl` blocks and trait support | None (except Java, which has class-based enums) |

## Enums with pattern matting
```rust
enum Message{
    Quit,
    Move{x: i32, y:i32},
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main(){
    let msg: Message = Message::Move{x: 1, y: 1};

     
    // Attempt to match the value of `msg` against the `Message::Move` pattern. 
    // If it matches, extract the `x` field into a new variable `a`, and extract the `y` field into a new variable `b`.

    if let Message::Move { x: a, y: b } = msg {

        // This block ONLY runs if `msg` is `Message::Move`. `a` and `b` are now in scope and hold the extracted coordinate values. 

        assert_eq!(a, b); 
    } else {
        
        // This block runs if `msg` is ANY OTHER variant of the `Message` enum. `a` and `b` do not exist in this scope.

        panic!("Error encountered!"); 
    }
    println!("Success!");
}
```