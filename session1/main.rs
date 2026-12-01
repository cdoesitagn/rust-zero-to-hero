fn main() {
    let s: String = give_ownership();
    println!("The string is: {}", s);
    println!("The representation of the string in bytes is: {:?}", s.as_bytes());
}

fn give_ownership() -> String {
    let s: String = String::from("Hello, Rust!");
    s
}
