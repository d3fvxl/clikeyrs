//! Clikeyrs - A Keyboard Trainer for Programmers
//!
//! This library provides a typing trainer specifically designed for programming languages.
//! It parses code files, extracts meaningful semantic blocks, and provides an interactive
//! terminal-based typing experience.

pub mod config;
pub mod core;
pub mod dictionary;
pub mod formatters;
pub mod parsers;
pub mod ui;

pub use config::Config;
pub use core::{Language, Statistics, Token, TokenType, TrainingResult};
pub use dictionary::Dictionary;
pub use parsers::LanguageParser;
pub use ui::ModernTerminalTrainer as TerminalTrainer;

/// Main application error type
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Parse(String),
    Config(String),
    Training(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "IO error: {}", e),
            Error::Parse(msg) => write!(f, "Parse error: {}", msg),
            Error::Config(msg) => write!(f, "Configuration error: {}", msg),
            Error::Training(msg) => write!(f, "Training error: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<regex::Error> for Error {
    fn from(e: regex::Error) -> Self {
        Error::Parse(format!("Regex error: {}", e))
    }
}

impl From<syn::Error> for Error {
    fn from(e: syn::Error) -> Self {
        Error::Parse(format!("Syntax error: {}", e))
    }
}

pub type Result<T> = std::result::Result<T, Error>;
