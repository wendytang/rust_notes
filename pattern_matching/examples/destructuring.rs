#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

enum Shape {
    Circle {
        center: Point,
        radius: u32,
    },
    Rectangle {
        top_left: Point,
        bottom_right: Point,
    },
    Unit,
}

fn describe_shape(shape: Shape) {
    match shape {
        Shape::Circle {
            center: Point { x, y },
            radius,
        } => {
            println!("circle at ({x}, {y}) with radius {radius}");
        }
        Shape::Rectangle {
            top_left: Point { x: left, y: top },
            bottom_right: Point {
                x: right,
                y: bottom,
            },
        } => {
            println!("rectangle from ({left}, {top}) to ({right}, {bottom})");
        }
        Shape::Unit => println!("unit shape with no fields"),
    }
}

fn main() {
    println!("1. Destructuring tuples:");
    let inventory = (12, "notebooks");
    let (count, item) = inventory;
    println!("there are {count} {item} in stock");

    println!("\n2. Destructuring structs:");
    let point = Point { x: 0, y: 7 };
    match point {
        Point { x: 0, y } => println!("point is on the y axis at {y}"),
        Point { x, y: 0 } => println!("point is on the x axis at {x}"),
        Point { x, y } => println!("point is at ({x}, {y})"),
    }

    println!("\n3. Destructuring nested enums and structs:");
    describe_shape(Shape::Circle {
        center: Point { x: 3, y: 4 },
        radius: 10,
    });
    describe_shape(Shape::Rectangle {
        top_left: Point { x: 0, y: 0 },
        bottom_right: Point { x: 5, y: 8 },
    });
    describe_shape(Shape::Unit);

    println!("\n4. Binding a matched value with @:");
    let response = Some(("server_error", 503));
    match response {
        Some((label, code @ 500..=599)) => {
            println!("{label} maps to retryable status code {code}");
        }
        Some((label, code)) => println!("{label} maps to status code {code}"),
        None => println!("no response received"),
    }
}
