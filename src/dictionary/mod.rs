//! Dictionary module for managing and iterating over semantic blocks

use crate::core::token::BlockDifficulty;
use crate::core::{Difficulty, Language, SemanticBlock};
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
    /// Number of blocks by difficulty
    pub difficulty_distribution: DifficultyDistribution,
    /// Average block size in characters
    pub average_block_size: usize,
    /// Source information (file paths, etc.)
    pub sources: Vec<String>,
}

/// Distribution of blocks by difficulty level
#[derive(Debug, Clone, Default)]
pub struct DifficultyDistribution {
    pub easy: usize,
    pub medium: usize,
    pub hard: usize,
    pub expert: usize,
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

    /// Filter blocks by difficulty
    pub fn filter_by_difficulty(&self, target_difficulty: Difficulty) -> Vec<&SemanticBlock> {
        self.blocks
            .iter()
            .filter(|block| block.is_suitable_for_difficulty(target_difficulty))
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

    /// Get blocks with specific block difficulty
    pub fn blocks_with_difficulty(&self, difficulty: BlockDifficulty) -> Vec<&SemanticBlock> {
        self.blocks
            .iter()
            .filter(|block| block.difficulty == difficulty)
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

        // Filter by difficulty
        filtered.retain(|block| block.is_suitable_for_difficulty(config.target_difficulty));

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
            difficulty_distribution: self.metadata.difficulty_distribution.clone(),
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

        let mut difficulty_distribution = DifficultyDistribution::default();
        let mut total_chars = 0;

        for block in blocks {
            total_chars += block.char_count();

            match block.difficulty {
                BlockDifficulty::Easy => difficulty_distribution.easy += 1,
                BlockDifficulty::Medium => difficulty_distribution.medium += 1,
                BlockDifficulty::Hard => difficulty_distribution.hard += 1,
                BlockDifficulty::Expert => difficulty_distribution.expert += 1,
            }
        }

        let average_block_size = if total_blocks > 0 {
            total_chars / total_blocks
        } else {
            0
        };

        Self {
            total_blocks,
            difficulty_distribution,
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
    pub difficulty_distribution: DifficultyDistribution,
}

impl DictionaryStats {
    /// Get estimated typing time in minutes (assuming 40 WPM)
    pub fn estimated_typing_time(&self) -> f64 {
        let words = self.total_characters as f64 / 5.0; // 5 chars per word
        words / 40.0 // 40 WPM
    }

    /// Check if the dictionary has enough content for training
    pub fn has_sufficient_content(&self, target_difficulty: Difficulty) -> bool {
        let min_blocks = match target_difficulty {
            Difficulty::Beginner => 10,
            Difficulty::Intermediate => 20,
            Difficulty::Advanced => 30,
        };

        self.total_blocks >= min_blocks && self.total_characters >= 500
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::token::{BlockDifficulty, SemanticBlockType};
    use crate::core::{Token, TokenType};

    fn create_test_block(content: &str, difficulty: BlockDifficulty) -> SemanticBlock {
        let token = Token::new(
            content.to_string(),
            TokenType::Identifier,
            1,
            0,
            Language::Rust,
        );

        SemanticBlock::new(vec![token], SemanticBlockType::Expression, difficulty)
    }

    #[test]
    fn test_dictionary_creation() {
        let blocks = vec![
            create_test_block("easy_block", BlockDifficulty::Easy),
            create_test_block("medium_block_with_more_content", BlockDifficulty::Medium),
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
    fn test_difficulty_filtering() {
        let blocks = vec![
            create_test_block("easy", BlockDifficulty::Easy),
            create_test_block(
                "hard_block_with_complex_content_that_should_be_filtered",
                BlockDifficulty::Hard,
            ),
        ];

        let parse_result = ParseResult {
            blocks,
            tokens: vec![],
            language: Language::Rust,
            stats: crate::parsers::traits::ParseStats::new(),
        };

        let dictionary = Dictionary::from_parse_result(parse_result, "test.rs".to_string());
        let beginner_blocks = dictionary.filter_by_difficulty(Difficulty::Beginner);

        // Only easy blocks should be suitable for beginners with short content
        assert!(beginner_blocks.len() >= 1);
    }

    #[test]
    fn test_dictionary_stats() {
        let blocks = vec![
            create_test_block("short", BlockDifficulty::Easy),
            create_test_block("longer_content", BlockDifficulty::Medium),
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
}
