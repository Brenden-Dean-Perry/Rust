fn main() {
    println!("{}", get_msg());
}

fn get_msg() -> &'static str {
    return "Hello, world!";
}