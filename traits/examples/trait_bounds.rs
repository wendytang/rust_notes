use std::fmt::{Debug, Display};

trait Estimate {
    fn estimate_minutes(&self) -> u32;
}

#[derive(Debug)]
struct Task {
    title: String,
    minutes: u32,
}

#[derive(Debug)]
struct Meeting {
    topic: String,
    attendees: u32,
}

impl Estimate for Task {
    fn estimate_minutes(&self) -> u32 {
        self.minutes
    }
}

impl Estimate for Meeting {
    fn estimate_minutes(&self) -> u32 {
        self.attendees * 15
    }
}

impl Display for Task {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Task: {}", self.title)
    }
}

impl Display for Meeting {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Meeting: {}", self.topic)
    }
}

fn print_estimate(item: &impl Estimate) {
    println!("Estimated time: {} minutes", item.estimate_minutes());
}

fn print_named_estimate<T>(item: &T)
where
    T: Estimate + Display + Debug,
{
    println!("{} takes {} minutes", item, item.estimate_minutes());
    println!("Debug view: {:?}", item);
}

fn pick_longer<'a, T>(first: &'a T, second: &'a T) -> &'a T
where
    T: Estimate,
{
    if first.estimate_minutes() >= second.estimate_minutes() {
        first
    } else {
        second
    }
}

fn main() {
    let task = Task {
        title: String::from("Write release notes"),
        minutes: 30,
    };

    let meeting = Meeting {
        topic: String::from("Architecture review"),
        attendees: 4,
    };

    print_estimate(&task);
    print_named_estimate(&task);
    print_named_estimate(&meeting);

    let refactor = Task {
        title: String::from("Refactor parser"),
        minutes: 90,
    };

    let longer = pick_longer(&task, &refactor);

    println!(
        "Longer task estimate: {} minutes",
        longer.estimate_minutes()
    );
}
