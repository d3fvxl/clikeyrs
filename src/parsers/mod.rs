//! Programming language parsers for extracting semantic blocks

use crate::core::Language;
use crate::Result;
use std::path::Path;

pub mod common;
pub mod rust;
pub mod traits;

pub use common::CommonParser;
pub use traits::{LanguageParser, ParseConfig, ParseResult};

/// Concrete parser enum to avoid object safety issues
pub enum Parser {
    Rust(Box<rust::RustParser>),
    Common(Box<CommonParser>),
}

impl LanguageParser for Parser {
    fn supported_language(&self) -> Language {
        match self {
            Parser::Rust(p) => p.supported_language(),
            Parser::Common(p) => p.supported_language(),
        }
    }

    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult> {
        match self {
            Parser::Rust(p) => p.parse_source(source, config),
            Parser::Common(p) => p.parse_source(source, config),
        }
    }

    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<crate::core::Token>> {
        match self {
            Parser::Rust(p) => p.tokenize_line(line, line_number),
            Parser::Common(p) => p.tokenize_line(line, line_number),
        }
    }

    fn group_into_blocks(
        &self,
        tokens: Vec<crate::core::Token>,
        config: &ParseConfig,
    ) -> Result<Vec<crate::core::SemanticBlock>> {
        match self {
            Parser::Rust(p) => p.group_into_blocks(tokens, config),
            Parser::Common(p) => p.group_into_blocks(tokens, config),
        }
    }
}

/// Factory for creating language-specific parsers
pub struct ParserFactory;

impl ParserFactory {
    /// Create a parser for the given language
    pub fn create_parser(language: Language) -> Parser {
        match language {
            #[allow(clippy::box_default)]
            Language::Rust => Parser::Rust(Box::new(rust::RustParser::new())),
            // Future parsers will be added here
            _ => Parser::Common(Box::new(CommonParser::new(language))),
        }
    }

    /// Detect language and create appropriate parser from file path
    pub fn from_file_path<P: AsRef<Path>>(path: P) -> Result<Parser> {
        let path = path.as_ref();
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| crate::Error::Parse("No file extension found".to_string()))?;

        let language = Language::from_extension(extension).ok_or_else(|| {
            crate::Error::Parse(format!("Unsupported file extension: {}", extension))
        })?;

        Ok(Self::create_parser(language))
    }
}

/// Parse a file and return semantic blocks
pub fn parse_file<P: AsRef<Path>>(path: P, config: ParseConfig) -> Result<ParseResult> {
    let parser = ParserFactory::from_file_path(&path)?;
    parser.parse_file(path.as_ref(), config)
}

/// Parse source code string with specified language
pub fn parse_source(source: &str, language: Language, config: ParseConfig) -> Result<ParseResult> {
    let parser = ParserFactory::create_parser(language);
    parser.parse_source(source, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_factory_rust() {
        let parser = ParserFactory::create_parser(Language::Rust);
        // Parser should be created successfully
        assert_eq!(parser.supported_language(), Language::Rust);
    }

    #[test]
    fn test_parser_from_extension() {
        let result = ParserFactory::from_file_path("test.rs");
        assert!(result.is_ok());

        let result = ParserFactory::from_file_path("test.unknown");
        assert!(result.is_err());
    }
}
