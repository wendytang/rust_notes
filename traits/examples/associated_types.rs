trait CollectOne {
    type Item;

    fn collect_one(&mut self) -> Option<Self::Item>;
}

struct NumberStack {
    values: Vec<i32>,
}

struct WordStack {
    values: Vec<String>,
}

impl CollectOne for NumberStack {
    type Item = i32;

    fn collect_one(&mut self) -> Option<Self::Item> {
        self.values.pop()
    }
}

impl CollectOne for WordStack {
    type Item = String;

    fn collect_one(&mut self) -> Option<Self::Item> {
        self.values.pop()
    }
}

fn drain_all<C>(collector: &mut C) -> Vec<C::Item>
where
    C: CollectOne,
{
    let mut items = Vec::new();

    while let Some(item) = collector.collect_one() {
        items.push(item);
    }

    items
}

fn main() {
    let mut numbers = NumberStack {
        values: vec![1, 2, 3],
    };

    let mut words = WordStack {
        values: vec![
            String::from("traits"),
            String::from("make"),
            String::from("abstractions"),
        ],
    };

    println!("Numbers: {:?}", drain_all(&mut numbers));
    println!("Words: {:?}", drain_all(&mut words));
}
