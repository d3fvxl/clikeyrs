// Simple function
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Simple struct
struct Point {
    x: i32,
    y: i32,
}

// Simple enum
enum Color {
    Red,
    Green,
    Blue,
}

// Simple impl
impl Point {
    fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}
