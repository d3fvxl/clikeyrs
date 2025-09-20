//! Programming language parsers for extracting semantic blocks

use crate::core::Language;
use crate::Result;
use std::path::Path;

pub mod ast_parser;
pub mod common;
pub mod ast_rust;
pub mod traits;

pub use ast_parser::{AstParser, AstParseConfig, AstParseResult, AstParseStats};
pub use common::CommonParser;
pub use ast_rust::AstRustParser;
pub use traits::{LanguageParser, ParseConfig, ParseResult, BlockGranularity};

/// Concrete parser enum to avoid object safety issues
pub enum Parser {
    AstRust(Box<ast_rust::AstRustParser>),
    Common(Box<CommonParser>),
}

impl LanguageParser for Parser {
    fn supported_language(&self) -> Language {
        match self {
            Parser::AstRust(p) => LanguageParser::supported_language(&**p),
            Parser::Common(p) => p.supported_language(),
        }
    }

    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult> {
        match self {
            Parser::AstRust(p) => LanguageParser::parse_source(&**p, source, config),
            Parser::Common(p) => p.parse_source(source, config),
        }
    }

    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<crate::core::Token>> {
        match self {
            Parser::AstRust(p) => p.tokenize_line(line, line_number),
            Parser::Common(p) => p.tokenize_line(line, line_number),
        }
    }

    fn group_into_blocks(
        &self,
        tokens: Vec<crate::core::Token>,
        config: &ParseConfig,
    ) -> Result<Vec<crate::core::SemanticBlock>> {
        match self {
            Parser::AstRust(p) => p.group_into_blocks(tokens, config),
            Parser::Common(p) => p.group_into_blocks(tokens, config),
        }
    }
}

/// Factory for creating language-specific parsers
pub struct ParserFactory;

impl ParserFactory {
    /// Create a parser for the given language (always uses AST parser for Rust)
    pub fn create_parser(language: Language) -> Parser {
        match language {
            Language::Rust => Parser::AstRust(Box::new(ast_rust::AstRustParser::new())),
            // Future parsers will be added here
            _ => Parser::Common(Box::new(CommonParser::new(language))),
        }
    }

    /// Create a parser based on configuration preferences (always uses AST for Rust)
    pub fn create_with_config(language: Language, _config: &ParseConfig) -> Parser {
        Self::create_parser(language)
    }

    /// Create an AST parser for the given language
    pub fn create_ast_parser(language: Language) -> Result<ast_rust::AstRustParser> {
        match language {
            Language::Rust => Ok(ast_rust::AstRustParser::new()),
            _ => Err(crate::Error::Parse(format!("No AST parser available for {}", language.name()))),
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
    let path_ref = path.as_ref();
    let extension = path_ref
        .extension()
        .and_then(|ext| ext.to_str())
        .ok_or_else(|| crate::Error::Parse("No file extension found".to_string()))?;

    let language = Language::from_extension(extension).ok_or_else(|| {
        crate::Error::Parse(format!("Unsupported file extension: {}", extension))
    })?;

    let parser = ParserFactory::create_parser(language);
    parser.parse_file(path_ref, config)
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
        // Parser should be created successfully and should be AST parser
        assert_eq!(parser.supported_language(), Language::Rust);
    }

    #[test]
    fn test_parser_from_extension() {
        let result = ParserFactory::from_file_path("test.rs");
        assert!(result.is_ok());

        let result = ParserFactory::from_file_path("test.unknown");
        assert!(result.is_err());
    }

    #[test]
    fn test_config_based_parser_creation() {
        let config = ParseConfig::new();
        let parser = ParserFactory::create_with_config(Language::Rust, &config);
        assert_eq!(parser.supported_language(), Language::Rust);

        let config = ParseConfig::advanced();
        let parser = ParserFactory::create_with_config(Language::Rust, &config);
        assert_eq!(parser.supported_language(), Language::Rust);
    }
}
