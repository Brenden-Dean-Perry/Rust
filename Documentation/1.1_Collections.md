# Collections

## Vector
Vectors allow you to store more than one value in a single data structure, of the same data type, in a contiguous piece of memory.

It is a contiguous, growable array type.

```rust
let mut _v:Vec<i32> = Vec::new(); // initialize new vector

let mut _v:Vec<i32> = vec![1, 2, 3]; // you can also use the macro vec![] to initialize with values

// Adding values
_v.push(5);
_v.push(6);
_v.push(7);
_v.push(8);
_v.push(9);

println!("{:?}", _v);
```
Output:
[1, 2, 3, 4, 5, 6, 7, 8, 9]

Element access:
``` rust
let mut _v:Vec<i32> = vec![1, 2, 3];
let third: &i32 = &_v[2]; // Direct indexing
```
Note: we don't want take ownership, therefore, we can store a reference to the element using &. Note: that we pass the element at the second index (third element) by reference: <code>&_v[2];</code>.

We can also use the get method:
``` rust
let third: Option<&i32> = _v.get(index: 2);

match third{
    Some(third: &i32) => println!("The third element is {third}"),
    None => println!("There is not third element")
}
```

Output:
The third element is 3.

## Hash map
Hash maps are a generic collection that take to type parameters that store values using a hashing function.

In other languages, a hash map maybe referred to as a a map, a hash map, hash table, dictionary, or associative array.

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();

scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

let score: &i32 = scores.get("Blue".to_string()).copied().unwrap_or(default: 0);

for (key: &String, value: &i32) in &scores{
    println!("{key}: {value}",);
}
```