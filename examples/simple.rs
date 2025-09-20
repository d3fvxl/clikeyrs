use std::collections::HashMap;

/// A simple struct for demonstration
pub struct Calculator {
    value: i32,
}

impl Calculator {
    /// Creates a new calculator
    pub fn new() -> Self {
        Self { value: 0 }
    }

    /// Adds a number to the current value
    pub fn add(&mut self, n: i32) -> &mut Self {
        self.value += n;
        self
    }

    /// Gets the current value
    pub fn get(&self) -> i32 {
        self.value
    }
}

/// A simple enum
#[derive(Debug)]
pub enum Operation {
    Add(i32),
    Subtract(i32),
    Multiply(i32),
}

/// A function that processes operations
pub fn process_operation(op: Operation) -> i32 {
    match op {
        Operation::Add(n) => n,
        Operation::Subtract(n) => -n,
        Operation::Multiply(n) => n * 2,
    }
}

/// Main function
fn main() {
    let mut calc = Calculator::new();
    calc.add(5).add(3);

    let result = calc.get();
    println!("Result: {}", result);

    let ops = vec![
        Operation::Add(10),
        Operation::Subtract(5),
    ];

    for op in ops {
        println!("Op result: {}", process_operation(op));
    }
}
