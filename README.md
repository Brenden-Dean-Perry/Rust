# Rust
An overview of the Rust programming language.

## Overview 
Rust is a modern, low-level systems programming language. It has become popular due to its speed and memory saftey benefits which avoid memory issues common in C and C++.

Rust compilation speed to machine code is extremely fast, which means the program builds an executable very quickly. Comparable to C & C++.

Rust is a statically typed language.

## Memory Management
- No methods for memory allocation (C, C++, ect.)
- No garbage collection (Java, Python, .Net, ect)

Intead, Rust relies on a unique concept of ownership and borrowing to avoid the slowness and lack of control associated with garbage collection, but without the risks associated with memory allocation / leaks.


## Tooling
<b>Cargo</b> is the package manager for Rust. Similar to NPM for node or pip for python.

## Common use cases
- Command line tooling
- Webassembly (you can compile Rust into fast binaries that run in the web browser!)
- Networking / Concurrency applications
- Embedeed system
- Efficient Microservices
- Python functions and module: Rust compiles into a Python module by producing a standard C-compatible dynamic library (.so on Linux/macOS or .pyd on Windows) that exposes a specific C initialization symbol (PyInit_<module_name>), using a toolset called PyO3 and Maturin. Because standard CPython is written in C, it natively knows how to load shared C libraries as Python modules. It is essentially the exact same C-API interface used by C extensions, except Rust automates the boilerplate and safety checks.


## Installation

Download Rustup here to install Rust locally:
https://rust-lang.org/tools/install/

Once installed, you can check your version and installation status by running:

Poweshell:
```powershell
rustc --version

cargo --version
```

To update you version of rust we run:
``` powershell
rustup --version
```

Note: You will also need C++ development dependencies. This is likely already installed through Visual Studio installer. You just need to make sure that C++ development is checked as an option on your installation of Visual Studio. If not, you can always modify your installation through the Visual Studio Installer.

## Getting Started

### Option 1: File based
You can create a rust program as follows:
1. Create a file with the rust extension ".rs"
2. Add the main function to the file; the main function is the entry point of any rust program. For example:

```rust
fn main(){
    println!("Hello, world!");  // print with new line
    print!("Test!") // print
}
```
3. In your terminal run:

```powershell
rustc Your_Filename.rs
```
This uses rust compilier to compile your program into an .exe file.

4. To run the created executable:
```powershell
.\Your_Filename
```
Note: you do not need the ".exe" extension to run the file.

### Option 2: Package manager (cargo) project (perferred)

1. Use cargo to initalize a project:
```powershell
cargo new YourProjectName
```
Alternatively, if you already have a project folder prepared you can run:

```powershell
cargo init
```
This will create a project in the directory you are in. 

2. This will create you project folder, along with some basic structure and files such as:
(a) A .toml file for the project configuration
(b) A .gitignore file
(c) A src directory for your project files.
(d) Inside of the src directory, there will be a file main.rs which should already have the main function. Again, as a reminder, this is the main entry point of your program.
(e) A target directory to store the build files. (Maynot show up until you compile your program for the first time.)

Note: one difference between the file based option and package manager project option is when you compile your program. Cargo creates a directory called target in which it saves the files it creates. In contrast, the file based method simply creates the files in place which isn't the cleanest. There may be a way to have rustc complie to a designated location but you can look that up if you want it.

3. In order to build, compile & run a project, run

```powershell
cargo run
```

This will recompile the project and run the .exe file.

## About Rust

- <b>Helpful error messages.</b> Rust's compiler diagnostics are among the best of any language. They point to the exact problem, explain it, and often suggest a fix.
- <b>Composition over inheritance. </b> Rust has no class inheritance. Behavior is shared through traits, and types are built by composing other types.
- <b>Ownership and borrowing. </b> Rust's ownership model prevents whole classes of memory errors and data races at compile time, without a garbage collector. Together with the Send and Sync traits, this makes concurrent code much safer, although logic bugs like deadlocks are still possible.
- <b>A small standard library. </b> Rust's standard library is deliberately minimal, so common needs like random numbers, regex, serialization and async runtimes come from crates. The ecosystem is large and high quality, and Cargo makes dependencies easy to manage, but some developers wish the standard library covered more. Even a modest project can pull in dozens of transitive dependencies, which adds build time and supply-chain considerations.

## Why is Rust so difficult to learn
Rust is deceptively simple. Its syntax looks like a clean, modern, high-level language, but underneath it is a systems language that makes you reason about memory directly. 

<u>Note: Rust is technically not a low-level language. It is a high-level langauge that gives developers access to low-level concerns such as memory and allocation.</u>

Ownership and borrowing are central to that. Every value has one owner, and references follow a strict rule: you can have many shared borrows or one mutable borrow, but not both at once. This is what lets Rust guarantee memory safety without a garbage collector.

Within a small, local piece of code, these rules are easy to follow. The trouble starts when you abstract. In most languages, a function boundary hides how memory is managed. In Rust, ownership is part of the interface: function signatures, struct definitions and trait bounds must all say who owns data and how long references live. Lifetimes, closures and async code make this harder still.

That is a big part of why Rust feels difficult. The difficulty is not that the rules are arbitrary, but that they surface at every level of abstraction.

Therefore, ownership under standard programming abstraction is what makes Rust difficult.



## More Learning Resources & Documentation

Resources and reference documentation can be found here:
https://rust-lang.org/learn/