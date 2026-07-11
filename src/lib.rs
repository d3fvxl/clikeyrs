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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_io_error_display() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file missing");
        let err = Error::Io(io_err);
        assert_eq!(err.to_string(), "IO error: file missing");
    }

    #[test]
    fn test_parse_error_display() {
        let err = Error::Parse("unexpected token".to_string());
        assert_eq!(err.to_string(), "Parse error: unexpected token");
    }

    #[test]
    fn test_config_error_display() {
        let err = Error::Config("missing field".to_string());
        assert_eq!(err.to_string(), "Configuration error: missing field");
    }

    #[test]
    fn test_training_error_display() {
        let err = Error::Training("session aborted".to_string());
        assert_eq!(err.to_string(), "Training error: session aborted");
    }

    #[test]
    fn test_error_trait_implementation() {
        let err = Error::Parse("bad input".to_string());
        let dyn_err: &dyn std::error::Error = &err;
        assert!(dyn_err.source().is_none());
        assert_eq!(dyn_err.to_string(), "Parse error: bad input");
    }

    #[test]
    fn test_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
        assert_eq!(err.to_string(), "IO error: denied");
    }

    #[test]
    fn test_from_regex_error() {
        let invalid_pattern = format!("{}unclosed", "(");
        let regex_err = regex::Regex::new(&invalid_pattern).unwrap_err();
        let err: Error = regex_err.into();
        match &err {
            Error::Parse(msg) => assert!(msg.starts_with("Regex error: ")),
            other => panic!("expected Error::Parse, got {:?}", other),
        }
    }

    #[test]
    fn test_from_syn_error() {
        let syn_err = syn::parse_str::<syn::Expr>("fn not an expr").unwrap_err();
        let err: Error = syn_err.into();
        match &err {
            Error::Parse(msg) => assert!(msg.starts_with("Syntax error: ")),
            other => panic!("expected Error::Parse, got {:?}", other),
        }
    }

    #[test]
    fn test_result_alias() {
        fn produces_error() -> Result<()> {
            Err(Error::Training("failed".to_string()))
        }

        let result = produces_error();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "Training error: failed");
    }
}
