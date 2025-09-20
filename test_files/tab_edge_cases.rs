// Tab edge cases test file for clikeyrs
// This file specifically tests various tab indentation scenarios

fn main() {
	// Single tab at start
	println!("Single tab indentation");

		// Double tab indentation
		println!("Double tab indentation");

			// Triple tab indentation
			println!("Triple tab indentation");
}

// Function with tab-indented body
fn tab_function() {
	let x = 1;
	let y = 2;
	println!("x + y = {}", x + y);
}

// If-else with tabs - the problematic case from the screenshot
fn if_else_tabs() {
	let condition = true;
	if condition {
		println!("True branch");
		let inner = 42;
		println!("Inner value: {}", inner);
	} else {
		println!("False branch");
		let other = 24;
		println!("Other value: {}", other);
	}
}

// Nested if-else with multiple tab levels
fn nested_conditions() {
	let x = 10;
	if x > 0 {
		println!("Positive");
		if x > 5 {
			println!("Greater than 5");
			if x > 8 {
				println!("Greater than 8");
			} else {
				println!("Between 6 and 8");
			}
		} else {
			println!("Between 1 and 5");
		}
	} else {
		println!("Zero or negative");
	}
}

// Match with tab indentation
fn match_tabs() {
	let value = 3;
	match value {
		1 => {
			println!("One");
		},
		2 => {
			println!("Two");
		},
		3 => {
			println!("Three");
			println!("Lucky number");
		},
		_ => {
			println!("Other");
		}
	}
}

// Struct with tab-indented fields
struct TabStruct {
	field1: i32,
	field2: String,
	field3: bool,
}

// Impl block with tab-indented methods
impl TabStruct {
	fn new() -> Self {
		Self {
			field1: 0,
			field2: String::new(),
			field3: false,
		}
	}

	fn method_with_tabs(&self) {
		if self.field3 {
			println!("Field3 is true");
		} else {
			println!("Field3 is false");
		}
	}
}

// For loop with tabs
fn for_loop_tabs() {
	for i in 0..3 {
		println!("Iteration: {}", i);
		for j in 0..2 {
			println!("  Inner: {}", j);
		}
	}
}

// While loop with tabs
fn while_loop_tabs() {
	let mut count = 0;
	while count < 3 {
		println!("Count: {}", count);
		count += 1;
		if count == 2 {
			println!("  Halfway there!");
		}
	}
}

// Mixed tabs and complex control flow
fn complex_tab_flow() {
	let numbers = vec![1, 2, 3, 4, 5];

	for num in numbers {
		if num % 2 == 0 {
			println!("Even: {}", num);
			if num > 2 {
				println!("  Large even number");
			}
		} else {
			println!("Odd: {}", num);
			match num {
				1 => {
					println!("  First odd");
				},
				3 => {
					println!("  Third number");
				},
				5 => {
					println!("  Last number");
				},
				_ => {
					println!("  Other odd");
				}
			}
		}
	}
}
