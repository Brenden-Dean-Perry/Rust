# UTF8 Encoding (strings)

Rust only has one string type in the whole language which is the string slice: str.

A string slice is usually seen in its borrowed form <code>&str</code>.

String slices are stored reference to some UTF-8  encoded string data stored elsewhere.

String literals are stored in the programs binary and are therefore string slices.

The String type is provided by Rust's standard library rather than coded into the core language.

Strings are UTF-8 encoded and are growable.
``` rust
let mut s = String::new() // creates  new, mutable, and growable string
```

Creating string:
``` rust
// Option 1
let s: String = "whatever".to_string()

// Option 2
let s: String = String::from("test");

// Option 3
let mut s: String = String::new();
s.push_str("Hello, World")' // push string
s.push("!"); // push charater
```

Combining Strings:

We combine strings with the '+' operator
``` rust
let s1: String = String::from("hello, ");
let s2: String = String::from("world!");
let s3: String = s1 + &s2; // note s1 has been moved here and can no longer be used
```

Note: We cannot add two owned variables. s1 ownership is borrowed and we concat with the str slice (aka a reference to s2's value).