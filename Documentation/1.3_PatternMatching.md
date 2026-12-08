# Pattern matching

Powerful construct that allows you to compare a value against a set of patterns, then execute different code based on which pattern matches.

Patterns can be made up of literal values, variable names, wildcardes, ect...

In match, all possible cases must be handle which is enforced by the compiler.

## Basic Example
```rust
enum Coin{
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8{
    match coin{
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

## If Let
In a match statement, every case has to be handled. This sometimes leads to annoying boilerplate code that is not necesary. Instead we can use if let to unwrap a value of an Option type.

``` rust
let config_max = Some(3u8)

match config_max{
    Some(max) => println!("The maximum is configured to be {}", max),
    _ => (), // Catch all returns unit type
}
```

Alternatively, we can use the if-let statement to do the exact same thing:

```rust
let config_max = Some(3u8) 

// Since we already know config_max holds a value we don't need to handle the case where there is no value.
if let Some(max) = config_max{
    println!("The maximum is configured to be {}", max);
} 
```

``` rust
enum Direction{
    East,
    West,
    North,
    South,
}

fn main(){
    let direct: Direction = Direction::South;

    match direct {
        Direction::East => println!("East"),
        Direction::South | Direction::North => {
            println!("South or North");
        }
        _ => println!("Other")
    }
}
```

```rust
fn main(){
    let boolean: bool = true;

    let binary: u8 = match boolean{
        true => 1,
        false => 0,
    }

    assert_eq!(binary, 1);
    println!("Success!");
}
```

## Matches!
<code>Matches!</code>
looks like match but you can do something different.

``` rust
fn main(){
    let alphabets = ['a', 'E', 'Z', '0', 'x', '9', 'Y'];

    for ab in alphabets{
        assert!(matches!(ab, 'A'..='Z' | 'a'..='z' | '0'..='9')) // Pattern match ranges
    }

    println!("Success!");
}
```

```rust
enum MyEnum{
    Foo,
    Bar
}

fn main(){
    let mut count = 0;

    let v: Vec<MyEnum> = vec![MyEnum::Foo, MyEnum::Bar, MyEnum::Foo];
    for e in v {
        // Checks if element e in v matches MyEnum::Foo.
        // Note: if conditions don't let us match on conditionals such as if e == MyEnum::Foo. This doesn't work! So we must us matches macro.
        if matches!(e, MyEnum::Foo){ 
            count += 1; // Adds one to the counter if match is found
        }
    }

    assert_eq!(count, 2);
    println!("Success!");
}
```

## Shadowing Example
```rust
fn main(){
    let age: Option<i32> = Some(30);
    if let Some(age) = age{ // Create a new variable with the same name. The age in Some(age) shawdows age previously declared.
        assert_eq!(age, 30);
    } // The new variable goes out of scope here.

    match age{
        Some(age) => println!("age is a new variable, and it's value is {}", age),
        _ => ()
    }
}
```

## Advanced Pattern Matching
```rust
fn match_number(n: i32){
    match n{
        1 => println!("One!"),
        2 | 3 | 4 | 5 => println!("match 2 -> 5"),
        6..=10 => println!("match 6 -> 10"),
        _ => println!("no match")
    }
}
```

## Value Extraction:

```rust
enum Message{
    Quit,
    Move{x: i32, y: i32},
    Write(String),
    ChangeColor(i32, i32, i32)
}

fn main(){
    let msgs: [Message; 3] = [
        Message::Quit,
        Message::Move{x:1, y:3},
        Message::ChangeColor(255, 255, 0)
    ];

    for msg in msgs{
        sho_message(msg)
    }

    println!("Success!");
}

fn show_message(msg: Message){
    match msg {
        Message::Move{x: a, y: b} =>{ // we are saving x and y to variables a and b
            assert_eq!(a, 1);
            assert_eq!(b, 3);
        },
        Message::ChangeColor(_, g, b) => { // we are discarding the first element and saving the second and third element in g and b, respectively.
            assert_eq!(g, 255);
            assert_eq!(b, 0);
        }
        _ => println!("No data")
    }
}
```
## Matching on struct values

The @ operator lets us create a variable that holds a value, at the same time we are testing that value to see whether it matches a pattern.
``` rust 
struct Point{
    x: i32,
    y: i32,
}

fn main(){
    let p: Point = Point {x:3, y:30};

    match p {
        Point{ x: x, y: 0} => println!("On the x axis at {}", x),
        Point {x: 0..=5, y: y @ (10| 20| 30)} => println!("On the y axis at {}", y), // we de-construct y into a new variable y and at the same time perform pattern matching.
        Point{x, y} => println!("On niether axis: ({}, {})", x, y)
    }
}
```

Another example:
```rust
enum Message{
    Hello { id: i32}
}

fn main(){
    let msg: Message = Message::Hello {id: 5};

    match msg{
        Message::Hello{
            id: id @ 3..=7, // deconstruct and pattern match with @ operator
        } => println!("Found an id in range [3, 7]: {}", id),
        Message::Hello {id: new_id @ (10 | 11| 12)} => {
            // deconstruct and pattern match with @ operator
            println!("Found an id in another range [10, 12]: {}", new_id)
            
        }
        Message::Hello{id} => println!("Found some other id: {}", id),
    }
}
```

A match guard is an additional if conditional specified after the patter in a match that must also match, along with the pattern matching, for that arm to be chosen.

```rust
fn main(){
    let num: Option<i32> = Some(4);
    let split: i32 = 5;
    match num{
        Some(x) if x < split => assert!(x < split), // Notice the additional conditional
        Some(x) => assert!(x >= split),
        None => (),
    }

    println!("Success!");
}
```

Ignoring remaining parts of the value with ..
```rust
fn main(){
    let numbers = (2, 4, 6, 8, 16, 32, 64, 128, 256, 512, 1024, 2048);

    match numbers {
        (first, .., last) =>{ // we deconstruct the first and last value using .. to ignore everything in between.
            assert_eq!(first, 2);
            assert_eq!(last, 2048)
        }
    }
    print!("Success");
}
```