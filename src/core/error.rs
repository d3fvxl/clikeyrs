//! Core error types for the keyboard trainer

use std::fmt;

/// Core errors that can occur in the application core
#[derive(Debug, Clone, PartialEq)]
pub enum CoreError {
    /// Invalid token data
    InvalidToken(String),
    /// Invalid semantic block structure
    InvalidSemanticBlock(String),
    /// Statistics calculation error
    StatisticsError(String),
    /// Language detection failed
    UnsupportedLanguage(String),
    /// Configuration validation error
    InvalidConfiguration(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidToken(msg) => write!(f, "Invalid token: {}", msg),
            CoreError::InvalidSemanticBlock(msg) => write!(f, "Invalid semantic block: {}", msg),
            CoreError::StatisticsError(msg) => write!(f, "Statistics error: {}", msg),
            CoreError::UnsupportedLanguage(lang) => write!(f, "Unsupported language: {}", lang),
            CoreError::InvalidConfiguration(msg) => write!(f, "Invalid configuration: {}", msg),
        }
    }
}

impl std::error::Error for CoreError {}

/// Result type for core operations
pub type CoreResult<T> = Result<T, CoreError>;
