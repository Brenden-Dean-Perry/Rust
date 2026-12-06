# Control Flow

## If statement
``` rust
let active: bool = true;

if active == true{
    println!("Active");
}
else{
    println!("Not active");
}
```

With else if:
``` rust
let age: i32 = 18;
if age >= 65 {
    println!("You are an elder");
}
if age >= 18 {
    println!("You are an adult");
}
else {
    println!("You are a kid");
}
```
Setting values with conditionals:
``` rust
let condition = true;
let number = if condition {5} else {6};
```

## Loops
Rust provides 3 times of loops:
1. Standard loop
2. while
3. for

### (Standard) Loop

<u> The unconditional loop: </u>
```rust
// Infinite loop
loop{
    println!("Hello world");
}
```
<u>Loop with external state and break conditions:</u>
``` rust
let mut counter = 0;
let result loop{
    counter += 1;

    if counter == 10{
        break counter * 2;
    }
}

println!("The result is {result}");
```
Output
The result is 20

<u>Nested loop labels:</u>

``` rust
let mut count = 0;
'counting_up: loop{ // label
    println!("count = {count}");
    let mut remaining = 10;

    loop{
        println!("remaining = {remaining}");
        if remaining == 9 {
            break;
        }
        if count == 2 {
            break 'counting_up; // break to label
        }
        remaining -= 1;
    }
}
```

### While loop

``` rust
let mut number = 3;
while number != 0 {
    println!("{number}");
    number -= 1;
}
```

### For loop

``` rust
let a = [1, 2, 3, 4, 5, 6];
for element in a {
    println!("{element}");
}
```

### Use of ranges

Loop using iterative (exclusive) range
``` rust
let mut sum: i32 = 0;
// from 0 (inclusive) to 4 (exclusive)
// Thus: loop 0, 1, 2, 3, stop
for i in 0..4{
    sum += 1
}
assert!(sum == 4)
```

Loop using iterative (inclusive) range
``` rust
let mut sum: i32 = 0;
// from 0 (inclusive) to 4 (inclusive)
// Thus: loop 0, 1, 2, 3, 4, stop
for i in 0..=4{
    sum += 1
}
assert!(sum == 5)
```

Reverse direction also works!
``` rust
let mut sum: i32 = 0;
// from 0 (inclusive) to 4 (exclusive)
// Thus: loop -3, -2, -1, 0, 1, stop
for i in -3..2{
    sum += 1
}
assert!(sum == -5)
```

Works with more than numbers:
``` rust
for c in 'a'..='z'{
    print!("{}", c);
}
```
Output:
```
abcdefghijklmnopqrstuvwxyz
```

Works with more than numbers:
``` rust
for c in 'a'..='z'{
    println!("{}", c as u8);
}
```
Output:
```
97
98
99
...
```
This prints our the ascii codes for the characters from a to z.

#### Other range methods
```rust
use std::ops::(Range, RangeInclusive);
fn main(){
    assert_eq!((1..5), Range{start: 1, end: 5});
    assert_eq!((1..=5), RangeInclusive{start: 1, end: 5});
    print!("Success");
}

```