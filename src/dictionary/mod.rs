//! Dictionary module for managing and iterating over semantic blocks

use crate::core::{Language, SemanticBlock, SemanticBlockType, Token, TokenType};
use crate::parsers::ParseResult;
use crate::Result;

pub mod iterator;
pub mod types;

pub use iterator::{BlockFilter, DictionaryIterator, IteratorConfig};
pub use types::{SessionConfig, TrainingSession};

/// Main dictionary structure for managing semantic blocks
#[derive(Debug, Clone)]
pub struct Dictionary {
    /// All available semantic blocks
    blocks: Vec<SemanticBlock>,
    /// The programming language these blocks represent
    language: Language,
    /// Metadata about the dictionary
    metadata: DictionaryMetadata,
}

/// Metadata about a dictionary
#[derive(Debug, Clone)]
pub struct DictionaryMetadata {
    /// Total number of blocks
    pub total_blocks: usize,
    /// Number of blocks by type
    pub block_type_distribution: BlockTypeDistribution,
    /// Average block size in characters
    pub average_block_size: usize,
    /// Source information (file paths, etc.)
    pub sources: Vec<String>,
}

/// Distribution of blocks by type
#[derive(Debug, Clone, Default)]
pub struct BlockTypeDistribution {
    pub functions: usize,
    pub types: usize,
    pub expressions: usize,
    pub other: usize,
}

impl Dictionary {
    /// Create a new dictionary from parse results
    pub fn from_parse_result(parse_result: ParseResult, source_name: String) -> Self {
        let blocks = parse_result.blocks;
        let language = parse_result.language;

        let metadata = DictionaryMetadata::from_blocks(&blocks, vec![source_name]);

        Self {
            blocks,
            language,
            metadata,
        }
    }

    /// Create a dictionary from formatted blocks
    pub fn from_formatted_blocks(formatted_blocks: Vec<String>, language: Language) -> Self {
        let semantic_blocks: Vec<SemanticBlock> = formatted_blocks
            .into_iter()
            .enumerate()
            .map(|(idx, formatted_text)| {
                // Create a token from the formatted text
                let token = Token::new(formatted_text, TokenType::Identifier, idx + 1, 0, language);

                // Create a semantic block with the token
                SemanticBlock::new(vec![token], SemanticBlockType::Expression)
            })
            .collect();

        let metadata =
            DictionaryMetadata::from_blocks(&semantic_blocks, vec!["formatted".to_string()]);

        Self {
            blocks: semantic_blocks,
            language,
            metadata,
        }
    }

    /// Create a dictionary from multiple parse results
    pub fn from_multiple_results(results: Vec<(ParseResult, String)>) -> Result<Self> {
        if results.is_empty() {
            return Err(crate::Error::Config(
                "Cannot create dictionary from empty results".to_string(),
            ));
        }

        let language = results[0].0.language;

        // Verify all results are for the same language
        for (result, _) in &results {
            if result.language != language {
                return Err(crate::Error::Config(format!(
                    "Mixed languages not supported: {} and {}",
                    language.name(),
                    result.language.name()
                )));
            }
        }

        let mut all_blocks = Vec::new();
        let mut sources = Vec::new();

        for (result, source_name) in results {
            all_blocks.extend(result.blocks);
            sources.push(source_name);
        }

        let metadata = DictionaryMetadata::from_blocks(&all_blocks, sources);

        Ok(Self {
            blocks: all_blocks,
            language,
            metadata,
        })
    }

    /// Get all blocks
    pub fn blocks(&self) -> &[SemanticBlock] {
        &self.blocks
    }

    /// Get the programming language
    pub fn language(&self) -> Language {
        self.language
    }

    /// Get dictionary metadata
    pub fn metadata(&self) -> &DictionaryMetadata {
        &self.metadata
    }

    /// Filter blocks by size range
    pub fn filter_by_size_range(&self, min_size: usize, max_size: usize) -> Vec<&SemanticBlock> {
        self.blocks
            .iter()
            .filter(|block| {
                let size = block.char_count();
                size >= min_size && size <= max_size
            })
            .collect()
    }

    /// Filter blocks by size range
    pub fn filter_by_size(&self, min_size: usize, max_size: usize) -> Vec<&SemanticBlock> {
        self.blocks
            .iter()
            .filter(|block| {
                let size = block.char_count();
                size >= min_size && size <= max_size
            })
            .collect()
    }

    /// Get blocks with specific block type
    pub fn blocks_with_type(
        &self,
        block_type: crate::core::token::SemanticBlockType,
    ) -> Vec<&SemanticBlock> {
        self.blocks
            .iter()
            .filter(|block| block.block_type == block_type)
            .collect()
    }

    /// Create an iterator with default configuration
    pub fn iter(&self) -> DictionaryIterator {
        DictionaryIterator::new(self.blocks.clone(), IteratorConfig::default())
    }

    /// Create an iterator with custom configuration
    pub fn iter_with_config(&self, config: IteratorConfig) -> DictionaryIterator {
        DictionaryIterator::new(self.blocks.clone(), config)
    }

    /// Create a training session
    pub fn create_session(&self, config: SessionConfig) -> TrainingSession {
        let filtered_blocks = self.apply_session_filters(&config);
        TrainingSession::new(filtered_blocks, config)
    }

    /// Apply session configuration filters to get appropriate blocks
    fn apply_session_filters(&self, config: &SessionConfig) -> Vec<SemanticBlock> {
        let mut filtered = self.blocks.clone();

        // Filter by size
        if let Some(max_size) = config.max_block_size {
            filtered.retain(|block| block.char_count() <= max_size);
        }

        if let Some(min_size) = config.min_block_size {
            filtered.retain(|block| block.char_count() >= min_size);
        }

        // Filter by block types
        if !config.include_comments {
            filtered.retain(|block| {
                !matches!(
                    block.block_type,
                    crate::core::token::SemanticBlockType::CommentBlock
                )
            });
        }

        if !config.include_imports {
            filtered.retain(|block| {
                !matches!(
                    block.block_type,
                    crate::core::token::SemanticBlockType::ImportGroup
                )
            });
        }

        // Limit total number of blocks if specified
        if let Some(limit) = config.block_limit {
            filtered.truncate(limit);
        }

        filtered
    }

    /// Get statistics about the dictionary
    pub fn stats(&self) -> DictionaryStats {
        let total_chars: usize = self.blocks.iter().map(|b| b.char_count()).sum();
        let avg_block_size = if !self.blocks.is_empty() {
            total_chars / self.blocks.len()
        } else {
            0
        };

        DictionaryStats {
            total_blocks: self.blocks.len(),
            total_characters: total_chars,
            average_block_size: avg_block_size,
            language: self.language,
            block_type_distribution: self.metadata.block_type_distribution.clone(),
        }
    }

    /// Merge another dictionary into this one
    pub fn merge(&mut self, other: Dictionary) -> Result<()> {
        if self.language != other.language {
            return Err(crate::Error::Config(format!(
                "Cannot merge dictionaries of different languages: {} and {}",
                self.language.name(),
                other.language.name()
            )));
        }

        self.blocks.extend(other.blocks);
        self.metadata.sources.extend(other.metadata.sources);
        self.metadata =
            DictionaryMetadata::from_blocks(&self.blocks, self.metadata.sources.clone());

        Ok(())
    }
}

impl DictionaryMetadata {
    /// Create metadata from a collection of blocks
    fn from_blocks(blocks: &[SemanticBlock], sources: Vec<String>) -> Self {
        let total_blocks = blocks.len();

        let mut block_type_distribution = BlockTypeDistribution::default();
        let mut total_chars = 0;

        for block in blocks {
            total_chars += block.char_count();

            match block.block_type {
                crate::core::token::SemanticBlockType::FunctionDefinition => {
                    block_type_distribution.functions += 1
                }
                crate::core::token::SemanticBlockType::TypeDefinition => {
                    block_type_distribution.types += 1
                }
                crate::core::token::SemanticBlockType::Expression => {
                    block_type_distribution.expressions += 1
                }
                _ => block_type_distribution.other += 1,
            }
        }

        let average_block_size = total_chars.checked_div(total_blocks).unwrap_or(0);

        Self {
            total_blocks,
            block_type_distribution,
            average_block_size,
            sources,
        }
    }
}

/// Statistics about a dictionary
#[derive(Debug, Clone)]
pub struct DictionaryStats {
    pub total_blocks: usize,
    pub total_characters: usize,
    pub average_block_size: usize,
    pub language: Language,
    pub block_type_distribution: BlockTypeDistribution,
}

impl DictionaryStats {
    /// Get estimated typing time in minutes (assuming 40 WPM)
    pub fn estimated_typing_time(&self) -> f64 {
        let words = self.total_characters as f64 / 5.0; // 5 chars per word
        words / 40.0 // 40 WPM
    }

    /// Check if the dictionary has enough content for training
    pub fn has_sufficient_content(&self) -> bool {
        self.total_blocks >= 3 && self.total_characters >= 50
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::token::SemanticBlockType;
    use crate::core::{Token, TokenType};

    fn create_test_block(content: &str) -> SemanticBlock {
        let token = Token::new(
            content.to_string(),
            TokenType::Identifier,
            1,
            0,
            Language::Rust,
        );

        SemanticBlock::new(vec![token], SemanticBlockType::Expression)
    }

    #[test]
    fn test_dictionary_creation() {
        let blocks = vec![
            create_test_block("easy_block"),
            create_test_block("medium_block_with_more_content"),
        ];

        let parse_result = ParseResult {
            blocks,
            tokens: vec![],
            language: Language::Rust,
            stats: crate::parsers::traits::ParseStats::new(),
        };

        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());

        assert_eq!(dictionary.language(), Language::Rust);
        assert_eq!(dictionary.blocks().len(), 2);
        assert_eq!(dictionary.metadata().sources, vec!["test.rs"]);
    }

    #[test]
    fn test_size_filtering() {
        let blocks = vec![
            create_test_block("short"),
            create_test_block(
                "this_is_a_very_long_block_that_should_be_filtered_out_when_using_size_constraints",
            ),
        ];

        let parse_result = ParseResult {
            blocks,
            tokens: vec![],
            language: Language::Rust,
            stats: crate::parsers::traits::ParseStats::new(),
        };

        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());
        let small_blocks = dictionary.filter_by_size_range(1, 20);

        // Only short blocks should pass the size filter
        assert!(!small_blocks.is_empty());
    }

    #[test]
    fn test_dictionary_stats() {
        let blocks = vec![
            create_test_block("short"),
            create_test_block("longer_content"),
        ];

        let parse_result = ParseResult {
            blocks,
            tokens: vec![],
            language: Language::Rust,
            stats: crate::parsers::traits::ParseStats::new(),
        };

        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());
        let stats = dictionary.stats();

        assert_eq!(stats.total_blocks, 2);
        assert!(stats.total_characters > 0);
        assert_eq!(stats.language, Language::Rust);
    }

    fn create_typed_block(content: &str, block_type: SemanticBlockType) -> SemanticBlock {
        let token = Token::new(
            content.to_string(),
            TokenType::Identifier,
            1,
            0,
            Language::Rust,
        );

        SemanticBlock::new(vec![token], block_type)
    }

    fn parse_result_with_blocks(blocks: Vec<SemanticBlock>, language: Language) -> ParseResult {
        ParseResult {
            blocks,
            tokens: vec![],
            language,
            stats: crate::parsers::traits::ParseStats::new(),
        }
    }

    #[test]
    fn test_dictionary_from_formatted_blocks() {
        let formatted = vec![
            "fn main() { println!(\"hi\"); }".to_string(),
            "let value = compute();".to_string(),
        ];

        let dictionary = Dictionary::from_formatted_blocks(formatted, Language::Rust);

        assert_eq!(dictionary.blocks().len(), 2);
        assert_eq!(dictionary.language(), Language::Rust);
        assert_eq!(dictionary.metadata().sources, vec!["formatted"]);
        assert_eq!(dictionary.metadata().total_blocks, 2);
        assert_eq!(dictionary.metadata().block_type_distribution.expressions, 2);
        assert_eq!(
            dictionary.blocks()[0].text_content(),
            "fn main() { println!(\"hi\"); }"
        );
    }

    #[test]
    fn test_dictionary_from_real_parse_pipeline() {
        let source = r#"fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn label() -> &'static str {
    "multi
line
string"
}
"#;
        let config = crate::parsers::ParseConfig::new().with_min_block_size(1);
        let parse_result = crate::parsers::parse_source(source, Language::Rust, config).unwrap();

        let dictionary = Dictionary::from_parse_result(parse_result, "snippet.rs".to_string());

        assert_eq!(dictionary.language(), Language::Rust);
        assert!(!dictionary.blocks().is_empty());

        let stats = dictionary.stats();
        assert!(stats.total_characters > 0);
        assert!(stats.average_block_size > 0);
    }

    #[test]
    fn test_from_multiple_results() {
        // Empty input is rejected
        assert!(Dictionary::from_multiple_results(vec![]).is_err());

        // Mixed languages are rejected
        let rust = parse_result_with_blocks(vec![create_test_block("rust_block")], Language::Rust);
        let python =
            parse_result_with_blocks(vec![create_test_block("py_block")], Language::Python);
        let mixed = Dictionary::from_multiple_results(vec![
            (rust.clone(), "a.rs".to_string()),
            (python, "b.py".to_string()),
        ]);
        assert!(mixed.is_err());

        // Same-language results are combined
        let more_rust =
            parse_result_with_blocks(vec![create_test_block("more_rust")], Language::Rust);
        let dictionary = Dictionary::from_multiple_results(vec![
            (rust, "a.rs".to_string()),
            (more_rust, "c.rs".to_string()),
        ])
        .unwrap();

        assert_eq!(dictionary.blocks().len(), 2);
        assert_eq!(dictionary.metadata().sources, vec!["a.rs", "c.rs"]);
    }

    #[test]
    fn test_filter_by_size_and_type() {
        let blocks = vec![
            create_typed_block("tiny", SemanticBlockType::Expression),
            create_typed_block(
                "fn long_function_definition() {}",
                SemanticBlockType::FunctionDefinition,
            ),
            create_typed_block("struct Config;", SemanticBlockType::TypeDefinition),
        ];
        let parse_result = parse_result_with_blocks(blocks, Language::Rust);
        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());

        let small = dictionary.filter_by_size(1, 10);
        assert_eq!(small.len(), 1);
        assert_eq!(small[0].text_content(), "tiny");

        let functions = dictionary.blocks_with_type(SemanticBlockType::FunctionDefinition);
        assert_eq!(functions.len(), 1);

        let types = dictionary.blocks_with_type(SemanticBlockType::TypeDefinition);
        assert_eq!(types.len(), 1);

        // Metadata distribution reflects the block types
        let distribution = &dictionary.metadata().block_type_distribution;
        assert_eq!(distribution.functions, 1);
        assert_eq!(distribution.types, 1);
        assert_eq!(distribution.expressions, 1);
        assert_eq!(distribution.other, 0);
    }

    #[test]
    fn test_dictionary_iterators() {
        let blocks = vec![
            create_test_block("first_block_content"),
            create_test_block("second_block_content"),
        ];
        let parse_result = parse_result_with_blocks(blocks, Language::Rust);
        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());

        let iterator = dictionary.iter();
        assert_eq!(iterator.total_blocks(), 2);

        let config = IteratorConfig::default()
            .with_shuffle(false)
            .with_max_iterations(1);
        let mut iterator = dictionary.iter_with_config(config);
        assert!(iterator.next().is_some());
        assert!(iterator.next().is_none());
    }

    #[test]
    fn test_create_session_applies_filters() {
        let blocks = vec![
            create_typed_block("let ok = 1;", SemanticBlockType::Expression),
            create_typed_block("// a comment block", SemanticBlockType::CommentBlock),
            create_typed_block("use std::io;", SemanticBlockType::ImportGroup),
            create_typed_block("x", SemanticBlockType::Expression), // Too small
            create_typed_block(
                "a_block_that_is_far_too_long_for_the_session_configuration_limits",
                SemanticBlockType::Expression,
            ),
        ];
        let parse_result = parse_result_with_blocks(blocks, Language::Rust);
        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());

        let config = SessionConfig {
            min_block_size: Some(5),
            max_block_size: Some(40),
            include_comments: false,
            include_imports: false,
            block_limit: Some(10),
            shuffle_seed: Some(42),
            ..Default::default()
        };

        let session = dictionary.create_session(config);
        let progress = session.progress();

        // Only the single normal expression survives all filters
        assert_eq!(progress.total_blocks, 1);
    }

    #[test]
    fn test_dictionary_merge() {
        let rust_a =
            parse_result_with_blocks(vec![create_test_block("first_rust_block")], Language::Rust);
        let rust_b =
            parse_result_with_blocks(vec![create_test_block("second_rust_block")], Language::Rust);
        let python =
            parse_result_with_blocks(vec![create_test_block("python_block")], Language::Python);

        let mut dictionary = Dictionary::from_parse_result(rust_a, "a.rs".to_string());
        let other = Dictionary::from_parse_result(rust_b, "b.rs".to_string());

        dictionary.merge(other).unwrap();
        assert_eq!(dictionary.blocks().len(), 2);
        assert_eq!(dictionary.metadata().sources, vec!["a.rs", "b.rs"]);
        assert_eq!(dictionary.metadata().total_blocks, 2);

        // Merging a different language fails
        let python_dict = Dictionary::from_parse_result(python, "c.py".to_string());
        assert!(dictionary.merge(python_dict).is_err());
    }

    #[test]
    fn test_stats_helpers() {
        // Empty dictionary handles division safely
        let empty = Dictionary::from_parse_result(
            parse_result_with_blocks(vec![], Language::Rust),
            "empty.rs".to_string(),
        );
        let empty_stats = empty.stats();
        assert_eq!(empty_stats.total_blocks, 0);
        assert_eq!(empty_stats.average_block_size, 0);
        assert!(!empty_stats.has_sufficient_content());
        assert_eq!(empty_stats.estimated_typing_time(), 0.0);

        // A dictionary with enough content reports as sufficient
        let blocks = vec![
            create_test_block("first_block_with_content"),
            create_test_block("second_block_with_content"),
            create_test_block("third_block_with_content"),
        ];
        let full = Dictionary::from_parse_result(
            parse_result_with_blocks(blocks, Language::Rust),
            "full.rs".to_string(),
        );
        let full_stats = full.stats();
        assert!(full_stats.has_sufficient_content());
        assert!(full_stats.estimated_typing_time() > 0.0);
        assert_eq!(
            full_stats.average_block_size,
            full_stats.total_characters / 3
        );
    }
}
