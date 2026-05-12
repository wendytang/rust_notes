fn classify_score(score: i32) -> &'static str {
    match score {
        value if value < 0 => "invalid: below zero",
        0..=59 => "needs practice",
        60..=79 => "passing",
        80..=100 => "strong",
        _ => "invalid: above one hundred",
    }
}

fn describe_temperature(celsius: i32) -> &'static str {
    match celsius {
        value if value <= 0 => "freezing or below",
        1..=15 => "cold",
        16..=25 => "comfortable",
        value if value > 25 && value <= 35 => "warm",
        _ => "extreme heat",
    }
}

fn main() {
    println!("1. Range patterns and guard conditions:");
    for score in [-5, 42, 71, 94, 120] {
        println!("{score}: {}", classify_score(score));
    }

    println!("\n2. Guards can express conditions ranges cannot:");
    for celsius in [-10, 8, 21, 31, 42] {
        println!("{celsius}C: {}", describe_temperature(celsius));
    }

    println!("\n3. Guards can compare multiple matched values:");
    let current_user = "admin";
    let action = ("delete_project", "admin");

    match action {
        ("delete_project", owner) if owner == current_user => {
            println!("{current_user} can delete their own project");
        }
        ("delete_project", owner) => println!("{current_user} cannot delete {owner}'s project"),
        (name, _) => println!("action {name} does not need an ownership check"),
    }
}
