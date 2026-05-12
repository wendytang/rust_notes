trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        format!("Preview: {}", self.summarize())
    }
}

struct BlogPost {
    title: String,
    author: String,
}

struct ReleaseNote {
    version: String,
    changes: Vec<String>,
}

impl Summary for BlogPost {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

impl Summary for ReleaseNote {
    fn summarize(&self) -> String {
        format!("{}: {} changes", self.version, self.changes.len())
    }
}

fn print_summary(item: &impl Summary) {
    println!("{}", item.preview());
}

fn main() {
    let post = BlogPost {
        title: String::from("Understanding Rust traits"),
        author: String::from("Rust learner"),
    };

    let release = ReleaseNote {
        version: String::from("v1.2.0"),
        changes: vec![
            String::from("Added search"),
            String::from("Improved error messages"),
        ],
    };

    print_summary(&post);
    print_summary(&release);

    println!();
    println!("Run additional examples with:");
    println!("cargo run --example basic_traits");
    println!("cargo run --example trait_bounds");
    println!("cargo run --example trait_objects");
    println!("cargo run --example associated_types");
}
