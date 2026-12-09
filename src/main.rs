// This is a simple Rust program that prints a message using a function.
// It compiles into a binary crate.
//extern crate my_example_project; // Link the rust library crate
use my_example_project::utilities::text; // Use the text module from the rust library

pub use my_example_project::utilities::text::demo as run_demo; // Alias the demo function as run_demo

fn main() {
    println!("{}", text::get_msg());
    run_demo(); // Call the demo function from the text module using the alias `run_demo`
}
