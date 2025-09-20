//! Sample Rust code for testing Clikeyrs debug functionality
//!
//! This file contains various Rust constructs to demonstrate
//! AST parsing and formatting capabilities.

use std::collections::HashMap;
use std::fmt::{Display, Formatter, Result as FmtResult};

/// A sample trait for demonstrating trait parsing
pub trait Processable {
    type Output;

    fn process(&self) -> Self::Output;
    fn validate(&self) -> bool {
        true
    }
}

/// Generic struct with constraints for testing complex parsing
#[derive(Debug, Clone, PartialEq)]
pub struct DataProcessor<T, E>
where
    T: Clone + Send + Sync,
    E: std::error::Error + Send + Sync + 'static,
{
    data: Vec<T>,
    cache: HashMap<String, T>,
    error_handler: Option<Box<dyn Fn(E) -> String + Send + Sync>>,
}

impl<T, E> DataProcessor<T, E>
where
    T: Clone + Send + Sync + Display,
    E: std::error::Error + Send + Sync + 'static,
{
    /// Creates a new data processor
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            cache: HashMap::new(),
            error_handler: None,
        }
    }

    /// Adds data to the processor
    pub fn add_data(&mut self, item: T) -> Result<(), ProcessorError> {
        if self.data.len() >= 1000 {
            return Err(ProcessorError::CapacityExceeded);
        }

        self.data.push(item);
        Ok(())
    }

    /// Processes all data items
    pub fn process_all(&self) -> Vec<String> {
        self.data
            .iter()
            .enumerate()
            .map(|(idx, item)| format!("Item {}: {}", idx, item))
            .collect()
    }
}

impl<T, E> Processable for DataProcessor<T, E>
where
    T: Clone + Send + Sync + Display,
    E: std::error::Error + Send + Sync + 'static,
{
    type Output = Vec<String>;

    fn process(&self) -> Self::Output {
        self.process_all()
    }
}

/// Custom error type for the processor
#[derive(Debug, thiserror::Error)]
pub enum ProcessorError {
    #[error("Processor capacity exceeded")]
    CapacityExceeded,

    #[error("Invalid data format: {message}")]
    InvalidFormat { message: String },

    #[error("Processing failed")]
    ProcessingFailed,
}

/// Function with complex pattern matching
pub fn analyze_data<T>(data: Option<Vec<T>>) -> AnalysisResult
where
    T: Clone + PartialEq,
{
    match data {
        Some(vec) if vec.is_empty() => AnalysisResult::Empty,
        Some(vec) if vec.len() == 1 => AnalysisResult::Single(vec.into_iter().next().unwrap()),
        Some(vec) if vec.len() > 100 => AnalysisResult::Large { count: vec.len() },
        Some(vec) => {
            let unique_count = vec.iter().collect::<std::collections::HashSet<_>>().len();
            AnalysisResult::Normal {
                total: vec.len(),
                unique: unique_count,
            }
        }
        None => AnalysisResult::Missing,
    }
}

/// Result type for analysis
#[derive(Debug)]
pub enum AnalysisResult<T = i32> {
    Empty,
    Single(T),
    Normal { total: usize, unique: usize },
    Large { count: usize },
    Missing,
}

impl<T: Display> Display for AnalysisResult<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            AnalysisResult::Empty => write!(f, "No data available"),
            AnalysisResult::Single(item) => write!(f, "Single item: {}", item),
            AnalysisResult::Normal { total, unique } => {
                write!(f, "Normal dataset: {} total, {} unique", total, unique)
            }
            AnalysisResult::Large { count } => write!(f, "Large dataset: {} items", count),
            AnalysisResult::Missing => write!(f, "Data is missing"),
        }
    }
}

/// Macro for creating processors
#[macro_export]
macro_rules! create_processor {
    ($data_type:ty) => {
        DataProcessor::<$data_type, ProcessorError>::new()
    };
    ($data_type:ty, $error_type:ty) => {
        DataProcessor::<$data_type, $error_type>::new()
    };
}

/// Async function for testing async parsing
pub async fn fetch_and_process_data(url: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // Simulate async operation
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    if url.is_empty() {
        return Err("Empty URL provided".into());
    }

    let mut processor = create_processor!(String);

    // Simulate data processing
    for i in 0..10 {
        processor.add_data(format!("Data item {}", i))?;
    }

    Ok(processor.process())
}

/// Constants and static items
pub const MAX_ITEMS: usize = 1000;
pub static GLOBAL_CONFIG: &str = "default_config";

/// Module for utilities
pub mod utils {
    use super::*;

    /// Utility function for validation
    pub fn validate_input<T: PartialEq>(input: &T, expected: &T) -> bool {
        input == expected
    }

    /// Type alias for convenience
    pub type StringProcessor = DataProcessor<String, ProcessorError>;
}

// Test functions for various scenarios
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_processor_creation() {
        let processor: DataProcessor<i32, ProcessorError> = DataProcessor::new();
        assert_eq!(processor.data.len(), 0);
    }

    #[test]
    fn test_data_analysis() {
        let data = Some(vec![1, 2, 3, 4, 5]);
        let result = analyze_data(data);

        match result {
            AnalysisResult::Normal { total, unique } => {
                assert_eq!(total, 5);
                assert_eq!(unique, 5);
            }
            _ => panic!("Unexpected result"),
        }
    }
}

/// Main function for demonstration
pub fn main() {
    let mut processor = create_processor!(String);

    // Add some sample data
    for i in 1..=5 {
        processor.add_data(format!("Sample {}", i)).unwrap();
    }

    // Process and display results
    let results = processor.process();
    println!("Processed {} items:", results.len());

    for result in results {
        println!("  {}", result);
    }
}
