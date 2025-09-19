//! Core types and structures for the keyboard trainer

pub mod error;
pub mod statistics;
pub mod token;

pub use error::CoreError;
pub use statistics::{Statistics, TrainingResult};
pub use token::{SemanticBlock, Token, TokenType};

/// Language identifier for parsers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    Python,
    JavaScript,
    Go,
    // Future languages can be added here
}

impl Language {
    /// Get file extension for the language
    pub fn extension(&self) -> &'static str {
        match self {
            Language::Rust => "rs",
            Language::Python => "py",
            Language::JavaScript => "js",
            Language::Go => "go",
        }
    }

    /// Detect language from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "rs" => Some(Language::Rust),
            "py" => Some(Language::Python),
            "js" => Some(Language::JavaScript),
            "go" => Some(Language::Go),
            _ => None,
        }
    }

    /// Get language name as string
    pub fn name(&self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::Python => "Python",
            Language::JavaScript => "JavaScript",
            Language::Go => "Go",
        }
    }
}

/// Difficulty level for training sessions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl Difficulty {
    /// Get maximum chunk size for this difficulty
    pub fn max_chunk_size(&self) -> usize {
        match self {
            Difficulty::Beginner => 20,
            Difficulty::Intermediate => 40,
            Difficulty::Advanced => 80,
        }
    }

    /// Get minimum accuracy threshold for this difficulty
    pub fn accuracy_threshold(&self) -> f64 {
        match self {
            Difficulty::Beginner => 85.0,
            Difficulty::Intermediate => 90.0,
            Difficulty::Advanced => 95.0,
        }
    }
}
