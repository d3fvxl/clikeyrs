//! Code formatters for converting AST blocks to formatted text

use crate::core::{ast_block::AstBlock, Language};
use crate::Result;

pub mod rust_formatter;

pub use rust_formatter::RustFormatter;

/// Trait for formatting AST blocks into readable, properly formatted code
pub trait CodeFormatter {
    /// Get the language this formatter supports
    fn supported_language(&self) -> Language;

    /// Format an AST block into properly formatted code
    fn format_block(&self, ast_block: &AstBlock) -> Result<String>;

    /// Check if this formatter can handle the given language
    fn supports_language(&self, language: Language) -> bool {
        self.supported_language() == language
    }

    /// Format multiple AST blocks
    fn format_blocks(&self, ast_blocks: &[AstBlock]) -> Result<Vec<String>> {
        ast_blocks
            .iter()
            .map(|block| self.format_block(block))
            .collect()
    }
}

/// Configuration for code formatting
#[derive(Debug, Clone)]
pub struct FormatConfig {
    /// Maximum line width for formatting
    pub max_width: usize,
    /// Number of spaces per indentation level
    pub indent_size: usize,
    /// Use tabs instead of spaces
    pub use_tabs: bool,
    /// Preserve original line breaks where possible
    pub preserve_line_breaks: bool,
}

impl Default for FormatConfig {
    fn default() -> Self {
        Self {
            max_width: 100,
            indent_size: 4,
            use_tabs: false,
            preserve_line_breaks: false,
        }
    }
}

impl FormatConfig {
    /// Create new default configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a compact formatting configuration
    pub fn compact() -> Self {
        Self {
            max_width: 80,
            indent_size: 2,
            use_tabs: false,
            preserve_line_breaks: false,
        }
    }

    /// Set maximum line width
    pub fn with_max_width(mut self, width: usize) -> Self {
        self.max_width = width;
        self
    }

    /// Set indentation size
    pub fn with_indent_size(mut self, size: usize) -> Self {
        self.indent_size = size;
        self
    }

    /// Enable/disable tab usage
    pub fn with_tabs(mut self, use_tabs: bool) -> Self {
        self.use_tabs = use_tabs;
        self
    }

    /// Enable/disable line break preservation
    pub fn with_preserve_line_breaks(mut self, preserve: bool) -> Self {
        self.preserve_line_breaks = preserve;
        self
    }
}

/// Fallback formatter that returns the original source text unchanged
pub struct FallbackFormatter {
    language: Language,
}

impl FallbackFormatter {
    /// Create a new fallback formatter for the given language
    pub fn new(language: Language) -> Self {
        Self { language }
    }
}

impl CodeFormatter for FallbackFormatter {
    fn supported_language(&self) -> Language {
        self.language
    }

    fn format_block(&self, ast_block: &AstBlock) -> Result<String> {
        // Return the original source text unchanged
        Ok(ast_block.source_text.clone())
    }
}

/// Factory function to create a formatter for a given language
pub fn create_formatter(language: Language) -> Box<dyn CodeFormatter> {
    match language {
        Language::Rust => Box::new(RustFormatter::new()),
        _ => Box::new(FallbackFormatter::new(language)),
    }
}

/// Format AST blocks using the appropriate formatter for the language
pub fn format_ast_blocks(ast_blocks: Vec<AstBlock>) -> Result<Vec<String>> {
    if ast_blocks.is_empty() {
        return Ok(Vec::new());
    }

    let language = ast_blocks[0].language;
    let formatter = create_formatter(language);
    formatter.format_blocks(&ast_blocks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ast_block::{AstBlock, AstBlockType};

    fn create_test_ast_block(content: &str, language: Language) -> AstBlock {
        AstBlock::new(
            AstBlockType::Expression,
            language,
            content.to_string(),
            1,
            1,
        )
    }

    #[test]
    fn test_fallback_formatter() {
        let formatter = FallbackFormatter::new(Language::Python);
        assert_eq!(formatter.supported_language(), Language::Python);

        let block = create_test_ast_block("def hello():\n    pass", Language::Python);
        let result = formatter.format_block(&block);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "def hello():\n    pass");
    }

    #[test]
    fn test_formatter_factory() {
        let rust_formatter = create_formatter(Language::Rust);
        assert_eq!(rust_formatter.supported_language(), Language::Rust);

        let python_formatter = create_formatter(Language::Python);
        assert_eq!(python_formatter.supported_language(), Language::Python);
    }

    #[test]
    fn test_format_config() {
        let config = FormatConfig::new()
            .with_max_width(80)
            .with_indent_size(2)
            .with_tabs(true)
            .with_preserve_line_breaks(true);

        assert_eq!(config.max_width, 80);
        assert_eq!(config.indent_size, 2);
        assert!(config.use_tabs);
        assert!(config.preserve_line_breaks);
    }

    #[test]
    fn test_format_multiple_blocks() {
        let blocks = vec![
            create_test_ast_block("fn test1() {}", Language::Rust),
            create_test_ast_block("fn test2() {}", Language::Rust),
        ];

        let result = format_ast_blocks(blocks);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }
}
