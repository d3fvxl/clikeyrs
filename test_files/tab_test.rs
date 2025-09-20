fn main() {
	println!("Hello, World!");

	// Simple if-else with tabs
	let x = 42;
	if x > 0 {
		println!("Positive number: {}", x);
		if x > 100 {
			println!("Large number!");
		} else {
			println!("Small to medium number");
		}
	} else {
		println!("Zero or negative");
	}

	// For loop with nested tabs
	for i in 0..5 {
		println!("Iteration: {}", i);
		if i % 2 == 0 {
			println!("\tEven number: {}", i);
		} else {
			println!("\tOdd number: {}", i);
		}
	}

	// Match expression with tabs
	let value = 3;
	match value {
		1 => {
			println!("One");
		},
		2 => println!("Two"),
		3 => {
			println!("Three");
			println!("The magic number");
		},
		_ => {
			println!("Something else");
		}
	}

	// Function call with tabs
	let result = calculate_sum(10, 20);
	println!("Result: {}", result);
}

fn calculate_sum(a: i32, b: i32) -> i32 {
	let sum = a + b;
	if sum > 50 {
		println!("Large sum detected");
		return sum * 2;
	}
	sum
}

struct Person {
	name: String,
	age: u32,
	email: String,
}

impl Person {
	fn new(name: String, age: u32, email: String) -> Self {
		Self {
			name,
			age,
			email,
		}
	}

	fn greet(&self) {
		println!("Hello, my name is {}", self.name);
		if self.age >= 18 {
			println!("I am an adult");
		} else {
			println!("I am a minor");
		}
	}

	fn update_age(&mut self, new_age: u32) {
		self.age = new_age;
		println!("Age updated to: {}", self.age);
	}
}

enum Color {
	Red,
	Green,
	Blue,
	RGB(u8, u8, u8),
	HSL {
		hue: f32,
		saturation: f32,
		lightness: f32,
	},
}

impl Color {
	fn describe(&self) -> String {
		match self {
			Color::Red => "Red color".to_string(),
			Color::Green => "Green color".to_string(),
			Color::Blue => "Blue color".to_string(),
			Color::RGB(r, g, b) => {
				format!("RGB color: ({}, {}, {})", r, g, b)
			},
			Color::HSL { hue, saturation, lightness } => {
				format!(
					"HSL color: hue={}, sat={}, light={}",
					hue, saturation, lightness
				)
			},
		}
	}

	fn is_primary(&self) -> bool {
		match self {
			Color::Red | Color::Green | Color::Blue => true,
			_ => false,
		}
	}
}

fn complex_function() {
	let mut numbers = Vec::new();

	for i in 1..=10 {
		numbers.push(i);
	}

	let filtered: Vec<i32> = numbers
		.iter()
		.filter(|&&x| x % 2 == 0)
		.map(|&x| x * 2)
		.collect();

	println!("Filtered numbers: {:?}", filtered);

	// Nested closures with tabs
	let processor = |input: i32| -> i32 {
		if input > 5 {
			input * 3
		} else {
			input + 1
		}
	};

	for num in &filtered {
		let processed = processor(*num);
		println!("Processed {} -> {}", num, processed);
	}
}

trait Drawable {
	fn draw(&self);

	fn area(&self) -> f64 {
		0.0
	}
}

struct Rectangle {
	width: f64,
	height: f64,
}

impl Drawable for Rectangle {
	fn draw(&self) {
		println!("Drawing rectangle: {}x{}", self.width, self.height);
		for row in 0..(self.height as usize) {
			for col in 0..(self.width as usize) {
				if row == 0 || row == (self.height as usize - 1) ||
				   col == 0 || col == (self.width as usize - 1) {
					print!("*");
				} else {
					print!(" ");
				}
			}
			println!();
		}
	}

	fn area(&self) -> f64 {
		self.width * self.height
	}
}

fn error_handling_example() -> Result<i32, String> {
	let input = "42";

	match input.parse::<i32>() {
		Ok(num) => {
			if num > 0 {
				Ok(num * 2)
			} else {
				Err("Number must be positive".to_string())
			}
		},
		Err(_) => {
			Err("Failed to parse number".to_string())
		}
	}
}

async fn async_function() {
	println!("Starting async operation");

	// Simulate some async work
	for i in 0..3 {
		println!("Async step: {}", i);
		// In real code, this would be something like:
		// tokio::time::sleep(Duration::from_millis(100)).await;
	}

	println!("Async operation completed");
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_calculate_sum() {
		assert_eq!(calculate_sum(2, 3), 5);
		assert_eq!(calculate_sum(30, 25), 110); // Should be doubled
	}

	#[test]
	fn test_person_creation() {
		let person = Person::new(
			"Alice".to_string(),
			25,
			"alice@example.com".to_string()
		);

		assert_eq!(person.name, "Alice");
		assert_eq!(person.age, 25);
	}

	#[test]
	fn test_color_descriptions() {
		let red = Color::Red;
		let rgb = Color::RGB(255, 128, 0);

		assert!(red.is_primary());
		assert!(!rgb.is_primary());
		assert_eq!(red.describe(), "Red color");
	}

	#[test]
	fn test_rectangle_area() {
		let rect = Rectangle {
			width: 5.0,
			height: 3.0,
		};

		assert_eq!(rect.area(), 15.0);
	}

	#[test]
	fn test_error_handling() {
		match error_handling_example() {
			Ok(result) => {
				assert_eq!(result, 84); // 42 * 2
			},
			Err(e) => {
				panic!("Unexpected error: {}", e);
			}
		}
	}
}

// Generic function with complex indentation
fn generic_example<T, U>(items: Vec<T>, transformer: impl Fn(T) -> U) -> Vec<U>
where
	T: Clone,
	U: std::fmt::Debug,
{
	let mut results = Vec::new();

	for item in items {
		let transformed = transformer(item);
		println!("Transformed: {:?}", transformed);
		results.push(transformed);
	}

	results
}

// Macro definition with tabs
macro_rules! debug_print {
	($($arg:tt)*) => {
		#[cfg(debug_assertions)]
		{
			println!("[DEBUG] {}", format!($($arg)*));
		}
	};
}

fn macro_usage_example() {
	debug_print!("This is a debug message");
	debug_print!("Value is: {}", 42);

	let values = vec![1, 2, 3, 4, 5];
	for (i, value) in values.iter().enumerate() {
		debug_print!("Item {}: {}", i, value);
		if *value > 3 {
			debug_print!("  Large value detected!");
		}
	}
}
