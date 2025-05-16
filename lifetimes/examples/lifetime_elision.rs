// Original version before elision:
fn first_word<'a>(s: &'a str) -> &'a str {
    s.split_whitespace().next().unwrap_or("")
}

// Example 2: Multiple input references, one output - needs explicit lifetime
fn longest_word<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() { s1 } else { s2 }
}

// Example 3: Method with &self - lifetime can be elided
struct Text {
    content: String,
}

impl Text {
    fn get_content(&self) -> &str {
        &self.content
    }
}

// Example 4: Multiple input references with different lifetimes - needs explicit annotation
fn store_and_return<'a, 'b>(primary: &'a str, temp: &'b str) -> &'a str {
    println!("Temporary: {}", temp);
    primary
}

fn main() {
    // Example 1
    let text = String::from("hello world");
    let word = first_word(&text);
    println!("First word: {}", word);

    // Example 2
    let s1 = String::from("short");
    let s2 = String::from("longer");
    let longest = longest_word(&s1, &s2);
    println!("Longest word: {}", longest);

    // Example 3
    let text = Text {
        content: String::from("some content"),
    };
    let content = text.get_content();
    println!("Content: {}", content);

    // Example 4
    let primary = String::from("primary");
    {
        let temp = String::from("temporary");
        let result = store_and_return(&primary, &temp);
        println!("Result: {}", result);
    }
} 