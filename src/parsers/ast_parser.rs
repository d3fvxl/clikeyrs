//! AST Parser trait for extracting AST blocks from source code

use crate::core::{ast_block::AstBlock, Language};
use crate::Result;

/// Trait for AST-based code parsing that extracts semantic blocks
/// without applying formatting
pub trait AstParser {
    /// Get the language this parser supports
    fn supported_language(&self) -> Language;

    /// Parse source code and extract AST blocks without formatting
    fn parse_source(&self, source: &str) -> Result<Vec<AstBlock>>;

    /// Extract AST blocks from a file
    fn parse_file(&self, path: &std::path::Path) -> Result<Vec<AstBlock>> {
        let source = std::fs::read_to_string(path)?;
        self.parse_source(&source)
    }

    /// Check if this parser can handle the given language
    fn supports_language(&self, language: Language) -> bool {
        self.supported_language() == language
    }
}

/// Configuration for AST parsing
#[derive(Debug, Clone)]
pub struct AstParseConfig {
    /// Include comment blocks in the output
    pub include_comments: bool,
    /// Include import/use statements
    pub include_imports: bool,
    /// Include function signatures separately from bodies
    pub separate_signatures: bool,
    /// Include impl block methods separately
    pub separate_methods: bool,
    /// Maximum size for a single block before splitting
    pub max_block_size: Option<usize>,
    /// Extract descriptions for learning purposes
    pub extract_descriptions: bool,
    /// Include control flow blocks (loops, conditionals, matches)
    pub include_control_blocks: bool,
    /// Extract individual match arms as separate blocks
    pub separate_match_arms: bool,
}

impl Default for AstParseConfig {
    fn default() -> Self {
        Self {
            include_comments: true,
            include_imports: false,
            separate_signatures: true,
            separate_methods: true,
            max_block_size: Some(500),
            extract_descriptions: true,
            include_control_blocks: true,
            separate_match_arms: false,
        }
    }
}

impl AstParseConfig {
    /// Create a new configuration with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a minimal configuration for basic parsing
    pub fn minimal() -> Self {
        Self {
            include_comments: false,
            include_imports: false,
            separate_signatures: false,
            separate_methods: false,
            max_block_size: None,
            extract_descriptions: false,
            include_control_blocks: false,
            separate_match_arms: false,
        }
    }

    /// Create an advanced configuration with all features enabled
    pub fn advanced() -> Self {
        Self {
            include_comments: true,
            include_imports: true,
            separate_signatures: true,
            separate_methods: true,
            max_block_size: Some(300),
            extract_descriptions: true,
            include_control_blocks: true,
            separate_match_arms: true,
        }
    }

    /// Enable comment inclusion
    pub fn with_comments(mut self, include: bool) -> Self {
        self.include_comments = include;
        self
    }

    /// Enable import inclusion
    pub fn with_imports(mut self, include: bool) -> Self {
        self.include_imports = include;
        self
    }

    /// Enable signature separation
    pub fn with_signature_separation(mut self, separate: bool) -> Self {
        self.separate_signatures = separate;
        self
    }

    /// Set maximum block size
    pub fn with_max_block_size(mut self, size: Option<usize>) -> Self {
        self.max_block_size = size;
        self
    }

    /// Enable description extraction
    pub fn with_descriptions(mut self, extract: bool) -> Self {
        self.extract_descriptions = extract;
        self
    }

    /// Enable control block inclusion
    pub fn with_control_blocks(mut self, include: bool) -> Self {
        self.include_control_blocks = include;
        self
    }

    /// Enable match arm separation
    pub fn with_separate_match_arms(mut self, separate: bool) -> Self {
        self.separate_match_arms = separate;
        self
    }
}

/// Result of AST parsing operation
#[derive(Debug, Clone)]
pub struct AstParseResult {
    /// The extracted AST blocks
    pub blocks: Vec<AstBlock>,
    /// The language that was parsed
    pub language: Language,
    /// Parsing statistics
    pub stats: AstParseStats,
}

/// Statistics about the AST parsing operation
#[derive(Debug, Clone, Default)]
pub struct AstParseStats {
    /// Total number of AST nodes processed
    pub total_ast_nodes: usize,
    /// Number of blocks extracted
    pub blocks_extracted: usize,
    /// Number of blocks that were split due to size limits
    pub blocks_split: usize,
    /// Total parsing time in milliseconds
    pub parse_time_ms: u64,
}

impl AstParseStats {
    /// Create new parsing statistics
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the start of parsing
    pub fn start_timing(&mut self) {
        // Implementation would use std::time::Instant in real usage
    }

    /// Record the end of parsing
    pub fn end_timing(&mut self) {
        // Implementation would calculate elapsed time
    }

    /// Record that a block was extracted
    pub fn record_block_extracted(&mut self) {
        self.blocks_extracted += 1;
    }

    /// Record that a block was split
    pub fn record_block_split(&mut self) {
        self.blocks_split += 1;
    }

    /// Record processing an AST node
    pub fn record_ast_node(&mut self) {
        self.total_ast_nodes += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_creation() {
        let config = AstParseConfig::new();
        assert!(config.include_comments);
        assert!(!config.include_imports);
        assert!(config.separate_signatures);
        assert_eq!(config.max_block_size, Some(500));
        assert!(config.include_control_blocks);
        assert!(!config.separate_match_arms);
    }

    #[test]
    fn test_config_builder_pattern() {
        let config = AstParseConfig::new()
            .with_comments(false)
            .with_imports(true)
            .with_max_block_size(Some(200))
            .with_descriptions(false)
            .with_control_blocks(false)
            .with_separate_match_arms(true);

        assert!(!config.include_comments);
        assert!(config.include_imports);
        assert_eq!(config.max_block_size, Some(200));
        assert!(!config.extract_descriptions);
        assert!(!config.include_control_blocks);
        assert!(config.separate_match_arms);
    }

    #[test]
    fn test_preset_configs() {
        let minimal = AstParseConfig::minimal();
        assert!(!minimal.include_comments);
        assert!(!minimal.separate_signatures);
        assert_eq!(minimal.max_block_size, None);
        assert!(!minimal.include_control_blocks);
        assert!(!minimal.separate_match_arms);

        let advanced = AstParseConfig::advanced();
        assert!(advanced.include_comments);
        assert!(advanced.separate_signatures);
        assert_eq!(advanced.max_block_size, Some(300));
        assert!(advanced.include_control_blocks);
        assert!(advanced.separate_match_arms);
    }

    #[test]
    fn test_parse_stats() {
        let mut stats = AstParseStats::new();
        stats.record_block_extracted();
        stats.record_block_split();
        stats.record_ast_node();

        assert_eq!(stats.blocks_extracted, 1);
        assert_eq!(stats.blocks_split, 1);
        assert_eq!(stats.total_ast_nodes, 1);
    }
}
