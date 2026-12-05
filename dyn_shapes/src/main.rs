trait Shape {
    fn name(&self) -> &str;
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}
struct Square {
    side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        self.radius * self.radius * 3.14
    }
    fn name(&self) -> &str {
        "Circle"
    }
}

impl Shape for Square {
    fn name(&self) -> &str {
        "Square"
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn main() {
    let shape1: Circle = Circle { radius: 2.0 };
    let shape2: Square = Square { side: 3.0 };
    let mut shapes: Vec<Box<dyn Shape>> = Vec::new();
    shapes.push(Box::new(shape1));
    shapes.push(Box::new(shape2));

    for shape in shapes {
        println!("shape :{} area {:.2} :", shape.name(), shape.area())
    }
}
