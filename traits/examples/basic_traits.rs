trait Describe {
    fn describe(&self) -> String;

    fn short_description(&self) -> String {
        String::from("No short description provided")
    }
}

struct Book {
    title: String,
    author: String,
    pages: u32,
}

struct PodcastEpisode {
    show: String,
    episode: String,
    minutes: u32,
}

impl Describe for Book {
    fn describe(&self) -> String {
        format!("'{}' by {}, {} pages", self.title, self.author, self.pages)
    }

    fn short_description(&self) -> String {
        format!("Book: {}", self.title)
    }
}

impl Describe for PodcastEpisode {
    fn describe(&self) -> String {
        format!("{} - {}, {} minutes", self.show, self.episode, self.minutes)
    }
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        author: String::from("Steve Klabnik and Carol Nichols"),
        pages: 560,
    };

    let episode = PodcastEpisode {
        show: String::from("Rustacean Station"),
        episode: String::from("Traits in practice"),
        minutes: 42,
    };

    println!("{}", book.describe());
    println!("{}", book.short_description());

    println!("{}", episode.describe());
    println!("{}", episode.short_description());
}
