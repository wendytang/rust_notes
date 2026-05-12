fn main() {
    println!("1. if let keeps a single-pattern match concise:");
    let favorite_language = Some("Rust");

    if let Some(language) = favorite_language {
        println!("favorite language: {language}");
    } else {
        println!("no favorite language recorded");
    }

    println!("\n2. while let repeats while a pattern keeps matching:");
    let mut stack = vec!["compile", "test", "format"];

    while let Some(step) = stack.pop() {
        println!("next step: {step}");
    }

    println!("\n3. match is still best when every case matters:");
    let config_value = Some("debug");
    match config_value {
        Some("debug") => println!("debug mode enabled"),
        Some("release") => println!("release mode enabled"),
        Some(other) => println!("unknown mode: {other}"),
        None => println!("mode not configured"),
    }
}
