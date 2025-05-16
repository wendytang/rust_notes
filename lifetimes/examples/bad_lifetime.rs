fn bad(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let string1 = String::from("short");
    let string2 = String::from("longer");
    let result = bad(&string1, &string2);
    println!("Result: {}", result);
} 