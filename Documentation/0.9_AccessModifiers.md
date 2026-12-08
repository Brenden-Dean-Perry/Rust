# Access modifiers, Modules & Module Reference

## Access Modifiers 
In Rust, access modifiers are called visibility modifiers, and everything is private by default (accessible only within the current module and its child submodules).

To expose items—such as functions, structs, struct fields, enums, or modules—you use the <u>pub</u> keyword.

Note: pub is used on any occasion to increase access. However, what follows pub determines how public it is.

pub is used to indicate visibility everywhere. But you can say pub(WHERE) to specify where the methods or parameters are public such as in the crate (aka the library but not outside).


| Modifier | Scope / Visibility | Equivalent Concept (e.g., C#) |
|---|---|---|
| `pub` | Visible everywhere (including external crates), provided all parent modules in its path are also accessible. | `public` |
| `pub(crate)` | Visible anywhere inside the current crate (library or binary), but hidden from external crates. | `internal` |
| `pub(in path)` | Visible within a specific ancestor module (e.g., `pub(in crate::api)`). | No direct equivalent |
| `pub(super)` | Visible to the parent module (and its descendants). | No direct equivalent |
| (none) or `pub(self)` | Visible only within the current module and its descendants. | `private` (at the module/file level) |

Note: Rust does not have a protected modifier because it uses composition and traits rather than class inheritance.


``` rust
mod network {
    // Public struct, but mixed field visibility
    pub struct Connection {
        pub host: String,          // Accessible everywhere
        pub(crate) port: u16,      // Accessible anywhere in this crate
        secret_key: String,        // Private to `network` and its children
    }

    // Accessible only to the parent module of `network`
    pub(super) fn reset_pool() {}
}
```


Key Rules & Exceptions
- Struct fields are private by default. Even if you declare a struct as pub struct User, its fields remain private unless individually marked pub.
- Enum variants are public by default. If you declare pub enum Status, all of its variants are automatically public.
- Trait items are public by default. Methods and associated types inside a pub trait are automatically public.
- Child modules can see parent items. A submodule can access private items defined in its ancestor modules without needing pub.
- Re-exporting. You can use pub use to expose an internal item at a shorter or public module path.

## Modules

Rust modules are named containers used to organize code into logical units and control item visibility (public vs. private) within a crate.

If you are coming from C#/.NET, think of modules as serving a <u> similar role to namespaces </u>, except they also strictly enforce encapsulation.


### Core Keywords & Mechanics

- Declaring modules (mod). You define a module using the mod keyword. It can hold functions, structs, enums, traits, constants, and even other nested modules.
- Privacy by default (pub). Everything inside a module is private to that module and its descendants by default. Parent modules and outside code cannot see internal items unless you explicitly expose them with the pub keyword.
- Bringing paths into scope (use). Just like using in C# or import in Python, the use keyword creates a shortcut to an item's path so you don't have to type the full namespace every time.


### Inline vs. Multi-File Modules

You can define modules inside a single file or split them across your filesystem:
1. Inline Module (Single File)

```rust
mod network {
    // Private by default: only code inside `network` can call this
    fn connect_internal() {}

    // Exposed outside the module via `pub`
    pub fn connect() {
        connect_internal();
    }
}

fn main() {
    network::connect(); // Works
    // network::connect_internal(); // Compile error: function is private
}
```

2. Splitting Across Files

When you write mod network; (with a semicolon instead of curly braces) inside src/main.rs, the compiler looks for the module's code in one of two places:
- src/network.rs (modern, preferred approach)
- src/network/mod.rs (older style, still supported)

If network has its own submodules (e.g., mod http; declared inside src/network.rs), the compiler looks for src/network/http.rs.

### Using Modules

To use a module from another file, declare it with mod filename; in your crate root (src/main.rs or src/lib.rs), and mark the items inside that file with pub so they are visible outside the module.


#### Step 1: Create the module file

Create a file named math.rs inside your src/ folder and make its function public:

```rust
// src/math.rs
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

#### Step 2: Declare and call it in main.rs

In src/main.rs, use mod math; (with a semicolon) to load src/math.rs into the project's module tree, then call it using :: or bring it into scope with use:
rust

``` rust
// src/main.rs
mod math; // Tells Rust to find and compile src/math.rs

// Optional: brings the function into scope so you don't have to type `math::`
use math::add;

fn main() {
    let sum1 = math::add(2, 3); // Full path
    let sum2 = add(2, 3);       // Short path via `use`
}
```

#### Important Rules to Remember

- Only declare mod once: You only write mod math; once in the parent file (main.rs or lib.rs). If a third file (like src/other.rs) wants to use math, it should not write mod math;—instead, it should write use crate::math::add;.

- Nested folders: If you want a module inside a folder (e.g., src/network/http.rs), you create src/network.rs containing pub mod http;, and then declare mod network; in src/main.rs.
