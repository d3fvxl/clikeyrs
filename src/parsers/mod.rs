//! Programming language parsers for extracting semantic blocks

use crate::core::Language;
use crate::Result;
use std::path::Path;

pub mod ast_parser;
pub mod ast_rust;
pub mod common;
pub mod traits;

pub use ast_parser::{AstParseConfig, AstParseResult, AstParseStats, AstParser};
pub use ast_rust::AstRustParser;
pub use common::CommonParser;
pub use traits::{BlockGranularity, LanguageParser, ParseConfig, ParseResult};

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
            Language::Rust => Parser::AstRust(Box::default()),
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
            _ => Err(crate::Error::Parse(format!(
                "No AST parser available for {}",
                language.name()
            ))),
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

    let language = Language::from_extension(extension)
        .ok_or_else(|| crate::Error::Parse(format!("Unsupported file extension: {}", extension)))?;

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

    #[test]
    fn test_parser_factory_common_fallback() {
        let parser = ParserFactory::create_parser(Language::Python);
        assert!(matches!(parser, Parser::Common(_)));
        assert_eq!(parser.supported_language(), Language::Python);
    }

    #[test]
    fn test_create_ast_parser() {
        assert!(ParserFactory::create_ast_parser(Language::Rust).is_ok());

        match ParserFactory::create_ast_parser(Language::Python) {
            Err(err) => assert!(err.to_string().contains("Python")),
            Ok(_) => panic!("expected error for unsupported AST language"),
        }
    }

    #[test]
    fn test_from_file_path_no_extension() {
        let result = ParserFactory::from_file_path("Makefile");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_source_rust_with_multiline_string() {
        let source = r#"fn banner() -> String {
    let text = "first line
second line
third line";
    text.to_string()
}
"#;

        let config = ParseConfig::new().with_min_block_size(1);
        let result = parse_source(source, Language::Rust, config).unwrap();

        assert_eq!(result.language, Language::Rust);
        assert!(!result.blocks.is_empty());

        // The extracted blocks should preserve the multiline literal contents
        let all_text: String = result
            .blocks
            .iter()
            .map(|b| b.text_content())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(all_text.contains("second line"));
        assert!(all_text.contains("banner"));
    }

    #[test]
    fn test_parse_source_python_via_common_parser() {
        let source = "import os\n\ndef greet(name):\n    return name\n";

        let config = ParseConfig::new().with_min_block_size(1);
        let result = parse_source(source, Language::Python, config).unwrap();

        assert_eq!(result.language, Language::Python);
        assert!(!result.blocks.is_empty());
        assert!(result.stats.total_lines >= 4);
    }

    #[test]
    fn test_parse_file_roundtrip() {
        let path = std::env::temp_dir().join("clikeyrs_parsers_mod_parse_file_test.rs");
        std::fs::write(&path, "fn main() {\n    println!(\"hello\");\n}\n").unwrap();

        let result = parse_file(&path, ParseConfig::new().with_min_block_size(1));
        std::fs::remove_file(&path).unwrap();

        let result = result.unwrap();
        assert_eq!(result.language, Language::Rust);
        assert!(!result.blocks.is_empty());
    }

    #[test]
    fn test_parse_file_error_cases() {
        // No file extension
        let result = parse_file("no_extension_here", ParseConfig::new());
        assert!(result.is_err());

        // Unsupported extension
        let result = parse_file("document.txt", ParseConfig::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_parser_enum_delegates_tokenize_and_group() {
        let config = ParseConfig::new();

        for language in [Language::Rust, Language::Python] {
            let parser = ParserFactory::create_parser(language);

            let tokens = parser.tokenize_line("let x = 42;", 1).unwrap();
            assert!(!tokens.is_empty());

            let blocks = parser.group_into_blocks(tokens, &config).unwrap();
            assert!(!blocks.is_empty());
        }
    }

    #[test]
    fn test_parser_enum_parse_source_common_variant() {
        let parser = ParserFactory::create_parser(Language::JavaScript);
        let result = parser
            .parse_source(
                "const answer = 42;\n",
                ParseConfig::new().with_min_block_size(1),
            )
            .unwrap();

        assert_eq!(result.language, Language::JavaScript);
        assert!(!result.blocks.is_empty());
    }
}
