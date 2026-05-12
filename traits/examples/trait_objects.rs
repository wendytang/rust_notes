trait Render {
    fn render(&self) -> String;
}

struct Heading {
    text: String,
}

struct Button {
    label: String,
    disabled: bool,
}

struct Paragraph {
    text: String,
}

impl Render for Heading {
    fn render(&self) -> String {
        format!("# {}", self.text)
    }
}

impl Render for Button {
    fn render(&self) -> String {
        if self.disabled {
            format!("[{} disabled]", self.label)
        } else {
            format!("[{}]", self.label)
        }
    }
}

impl Render for Paragraph {
    fn render(&self) -> String {
        self.text.clone()
    }
}

fn render_page(components: &[Box<dyn Render>]) {
    for component in components {
        println!("{}", component.render());
    }
}

fn call_to_action(is_signed_in: bool) -> Box<dyn Render> {
    if is_signed_in {
        Box::new(Button {
            label: String::from("Open dashboard"),
            disabled: false,
        })
    } else {
        Box::new(Button {
            label: String::from("Sign in"),
            disabled: false,
        })
    }
}

fn main() {
    let page: Vec<Box<dyn Render>> = vec![
        Box::new(Heading {
            text: String::from("Trait objects"),
        }),
        Box::new(Paragraph {
            text: String::from("Different concrete types can share one trait object type."),
        }),
        call_to_action(false),
    ];

    render_page(&page);
}
