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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_token_display() {
        let err = CoreError::InvalidToken("empty content".to_string());
        assert_eq!(err.to_string(), "Invalid token: empty content");
    }

    #[test]
    fn test_invalid_semantic_block_display() {
        let err = CoreError::InvalidSemanticBlock("no tokens".to_string());
        assert_eq!(err.to_string(), "Invalid semantic block: no tokens");
    }

    #[test]
    fn test_statistics_error_display() {
        let err = CoreError::StatisticsError("division by zero".to_string());
        assert_eq!(err.to_string(), "Statistics error: division by zero");
    }

    #[test]
    fn test_unsupported_language_display() {
        let err = CoreError::UnsupportedLanguage("brainfuck".to_string());
        assert_eq!(err.to_string(), "Unsupported language: brainfuck");
    }

    #[test]
    fn test_invalid_configuration_display() {
        let err = CoreError::InvalidConfiguration("bad value".to_string());
        assert_eq!(err.to_string(), "Invalid configuration: bad value");
    }

    #[test]
    fn test_error_trait_implementation() {
        let err = CoreError::InvalidToken("test".to_string());
        let dyn_err: &dyn std::error::Error = &err;
        assert!(dyn_err.source().is_none());
        assert_eq!(dyn_err.to_string(), "Invalid token: test");
    }

    #[test]
    fn test_error_clone_and_equality() {
        let err = CoreError::StatisticsError("oops".to_string());
        let cloned = err.clone();
        assert_eq!(err, cloned);
        assert_ne!(err, CoreError::StatisticsError("other".to_string()));
        assert_ne!(err, CoreError::InvalidToken("oops".to_string()));
    }

    #[test]
    fn test_core_result_type() {
        fn succeeds() -> CoreResult<u32> {
            Ok(42)
        }

        fn fails() -> CoreResult<u32> {
            Err(CoreError::InvalidToken("bad".to_string()))
        }

        assert_eq!(succeeds(), Ok(42));
        assert_eq!(fails(), Err(CoreError::InvalidToken("bad".to_string())));
    }
}
