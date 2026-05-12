#[derive(Debug)]
enum TaskStatus {
    Todo,
    InProgress { owner: String, percent: u8 },
    Blocked(String),
    Done,
}

#[derive(Debug)]
enum Command {
    Add { title: String, priority: u8 },
    Complete(u32),
    ShowAll,
}

fn print_status(status: &TaskStatus) {
    match status {
        TaskStatus::Todo => println!("status: ready to start"),
        TaskStatus::InProgress { owner, percent } if *percent >= 80 => {
            println!("status: almost done by {owner} ({percent}%)");
        }
        TaskStatus::InProgress { owner, percent } => {
            println!("status: {owner} is working on it ({percent}%)");
        }
        TaskStatus::Blocked(reason) => println!("status: blocked because {reason}"),
        TaskStatus::Done => println!("status: finished"),
    }
}

fn handle_command(command: Command) {
    match command {
        Command::Add {
            title,
            priority: 1..=3,
        } => {
            println!("add high-priority task: {title}");
        }
        Command::Add { title, priority } => {
            println!("add task: {title} with priority {priority}");
        }
        Command::Complete(id) => println!("complete task #{id}"),
        Command::ShowAll => println!("show every task"),
    }
}

fn main() {
    let statuses = [
        TaskStatus::Todo,
        TaskStatus::InProgress {
            owner: String::from("Ari"),
            percent: 45,
        },
        TaskStatus::InProgress {
            owner: String::from("Kai"),
            percent: 90,
        },
        TaskStatus::Blocked(String::from("waiting for review")),
        TaskStatus::Done,
    ];

    println!("1. Matching enum variants:");
    for status in &statuses {
        print_status(status);
    }

    println!("\n2. Matching commands with destructuring:");
    handle_command(Command::Add {
        title: String::from("write pattern matching notes"),
        priority: 2,
    });
    handle_command(Command::Complete(42));
    handle_command(Command::ShowAll);

    println!("\n3. Using if let for one interesting case:");
    let maybe_owner = Some("Sam");
    if let Some(owner) = maybe_owner {
        println!("task has an owner: {owner}");
    }
}
