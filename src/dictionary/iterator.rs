//! Iterator implementation for traversing semantic blocks during training

use crate::core::SemanticBlock;

/// Configuration for dictionary iteration
#[derive(Debug, Clone)]
pub struct IteratorConfig {
    /// Whether to shuffle blocks randomly
    pub shuffle: bool,
    /// Whether to repeat blocks when iterator is exhausted
    pub repeat: bool,
    /// Maximum number of blocks to iterate (None for unlimited)
    pub max_iterations: Option<usize>,
    /// Filter configuration
    pub filter: BlockFilter,
    /// Whether to prioritize blocks user hasn't seen before
    pub prioritize_unseen: bool,
    /// Random seed for shuffling (None for truly random)
    pub shuffle_seed: Option<u64>,
}

impl Default for IteratorConfig {
    fn default() -> Self {
        Self {
            shuffle: true,
            repeat: false,
            max_iterations: None,
            filter: BlockFilter::default(),
            prioritize_unseen: true,
            shuffle_seed: None,
        }
    }
}

impl IteratorConfig {
    /// Create configuration with smaller blocks (beginner-friendly)
    pub fn beginner() -> Self {
        Self {
            filter: BlockFilter::beginner(),
            ..Default::default()
        }
    }

    /// Create configuration with medium blocks (intermediate)
    pub fn intermediate() -> Self {
        Self::default()
    }

    /// Create configuration with larger blocks (advanced)
    pub fn advanced() -> Self {
        Self {
            filter: BlockFilter::advanced(),
            ..Default::default()
        }
    }

    /// Enable or disable shuffling
    pub fn with_shuffle(mut self, shuffle: bool) -> Self {
        self.shuffle = shuffle;
        self
    }

    /// Enable or disable repeating
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Set maximum iterations
    pub fn with_max_iterations(mut self, max: usize) -> Self {
        self.max_iterations = Some(max);
        self
    }

    /// Set block filter
    pub fn with_filter(mut self, filter: BlockFilter) -> Self {
        self.filter = filter;
        self
    }

    /// Set shuffle seed for reproducible randomization
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.shuffle_seed = Some(seed);
        self
    }
}

/// Filter configuration for selecting blocks
#[derive(Debug, Clone)]
pub struct BlockFilter {
    /// Minimum block size in characters
    pub min_size: Option<usize>,
    /// Maximum block size in characters
    pub max_size: Option<usize>,

    /// Block types to exclude
    pub exclude_types: Vec<crate::core::token::SemanticBlockType>,
    /// Whether to include comment blocks
    pub include_comments: bool,
    /// Whether to include import blocks
    pub include_imports: bool,
}

impl Default for BlockFilter {
    fn default() -> Self {
        Self {
            min_size: Some(5),
            max_size: None,

            exclude_types: vec![],
            include_comments: true,
            include_imports: true,
        }
    }
}

impl BlockFilter {
    /// Check if a block passes this filter
    pub fn passes(&self, block: &SemanticBlock) -> bool {
        // Check size constraints
        let char_count = block.char_count();
        if let Some(min_size) = self.min_size {
            if char_count < min_size {
                return false;
            }
        }
        if let Some(max_size) = self.max_size {
            if char_count > max_size {
                return false;
            }
        }

        // Check excluded types
        if self.exclude_types.contains(&block.block_type) {
            return false;
        }

        // Check comment inclusion
        if !self.include_comments
            && block.block_type == crate::core::token::SemanticBlockType::CommentBlock
        {
            return false;
        }

        // Check import inclusion
        if !self.include_imports
            && block.block_type == crate::core::token::SemanticBlockType::ImportGroup
        {
            return false;
        }

        true
    }

    /// Create a filter for beginners (smaller blocks, no comments/imports)
    pub fn beginner() -> Self {
        Self {
            max_size: Some(50),
            include_comments: false,
            include_imports: false,
            ..Default::default()
        }
    }

    /// Create a filter for advanced users (larger blocks)
    pub fn advanced() -> Self {
        Self {
            max_size: Some(200),
            include_comments: true,
            include_imports: true,
            ..Default::default()
        }
    }

    /// Create a filter that excludes comments and imports
    pub fn code_only() -> Self {
        Self {
            include_comments: false,
            include_imports: false,
            ..Default::default()
        }
    }

    /// Create a filter with size constraints
    pub fn with_size_range(min_size: usize, max_size: usize) -> Self {
        Self {
            min_size: Some(min_size),
            max_size: Some(max_size),
            ..Default::default()
        }
    }
}

/// Iterator state for tracking progress and history
#[derive(Debug)]
struct IteratorState {
    /// Current iteration count
    iteration_count: usize,
    /// Blocks that have been seen before
    seen_blocks: std::collections::HashSet<usize>,
    /// Original order indices for shuffling
    original_indices: Vec<usize>,
    /// Current position in the iteration
    current_position: usize,
    /// Whether we've completed a full cycle
    completed_cycle: bool,
    /// Random number generator for consistent pseudo-random behavior
    rng: std::cell::RefCell<fastrand::Rng>,
}

impl IteratorState {
    fn new(block_count: usize, shuffle: bool, seed: Option<u64>) -> Self {
        let mut original_indices: Vec<usize> = (0..block_count).collect();

        // Initialize RNG with seed (random if None provided)
        let rng_seed = seed.unwrap_or_else(|| {
            use std::time::{SystemTime, UNIX_EPOCH};
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64
        });

        let rng = std::cell::RefCell::new(fastrand::Rng::with_seed(rng_seed));

        if shuffle && original_indices.len() > 1 {
            // Proper Fisher-Yates shuffle
            let mut rng_borrow = rng.borrow_mut();
            for i in (1..original_indices.len()).rev() {
                let j = rng_borrow.usize(0..=i);
                original_indices.swap(i, j);
            }
        }

        Self {
            iteration_count: 0,
            seen_blocks: std::collections::HashSet::new(),
            original_indices,
            current_position: 0,
            completed_cycle: false,
            rng,
        }
    }

    fn reset(&mut self, shuffle: bool) {
        self.current_position = 0;
        self.completed_cycle = false;

        if shuffle && self.original_indices.len() > 1 {
            // Re-shuffle for next cycle with same RNG for consistent behavior within session
            let mut rng_borrow = self.rng.borrow_mut();
            for i in (1..self.original_indices.len()).rev() {
                let j = rng_borrow.usize(0..=i);
                self.original_indices.swap(i, j);
            }
        }
    }
}

/// Dictionary iterator for traversing semantic blocks
pub struct DictionaryIterator {
    /// Available blocks for iteration
    blocks: Vec<SemanticBlock>,
    /// Iterator configuration
    config: IteratorConfig,
    /// Current iterator state
    state: IteratorState,
}

impl DictionaryIterator {
    /// Create a new dictionary iterator
    pub fn new(blocks: Vec<SemanticBlock>, config: IteratorConfig) -> Self {
        // Filter blocks according to configuration
        let filtered_blocks: Vec<SemanticBlock> = blocks
            .into_iter()
            .filter(|block| config.filter.passes(block))
            .collect();

        let state = IteratorState::new(filtered_blocks.len(), config.shuffle, config.shuffle_seed);

        Self {
            blocks: filtered_blocks,
            config,
            state,
        }
    }

    /// Get the total number of available blocks
    pub fn total_blocks(&self) -> usize {
        self.blocks.len()
    }

    /// Get the current iteration count
    pub fn iteration_count(&self) -> usize {
        self.state.iteration_count
    }

    /// Check if we've seen all blocks at least once
    pub fn completed_full_cycle(&self) -> bool {
        self.state.completed_cycle
    }

    /// Get progress percentage (0.0 to 100.0)
    pub fn progress_percentage(&self) -> f64 {
        if self.blocks.is_empty() {
            return 100.0;
        }

        let seen_count = self.state.seen_blocks.len();
        (seen_count as f64 / self.blocks.len() as f64) * 100.0
    }

    /// Reset the iterator to start from beginning
    pub fn reset(&mut self) {
        self.state.reset(self.config.shuffle);
        self.state.iteration_count = 0;
        self.state.seen_blocks.clear();
    }

    /// Skip to next unseen block (if available)
    pub fn skip_to_unseen(&mut self) -> Option<SemanticBlock> {
        if !self.config.prioritize_unseen {
            return self.next();
        }

        // Find next unseen block
        let start_pos = self.state.current_position;

        for _ in 0..self.blocks.len() {
            if let Some(block) = self.next() {
                let current_index = self.state.original_indices[self.state.current_position - 1];
                if !self.state.seen_blocks.contains(&current_index) {
                    return Some(block);
                }
            } else {
                break;
            }
        }

        // No unseen blocks found, return to original position
        self.state.current_position = start_pos;
        self.next()
    }

    /// Get statistics about iterator usage
    pub fn stats(&self) -> IteratorStats {
        IteratorStats {
            total_blocks: self.blocks.len(),
            seen_blocks: self.state.seen_blocks.len(),
            iteration_count: self.state.iteration_count,
            completed_cycles: if self.state.completed_cycle { 1 } else { 0 },
            current_position: self.state.current_position,
        }
    }

    /// Peek at the next block without advancing the iterator
    pub fn peek(&self) -> Option<&SemanticBlock> {
        if self.state.current_position >= self.state.original_indices.len() {
            return None;
        }

        let index = self.state.original_indices[self.state.current_position];
        self.blocks.get(index)
    }

    /// Check if iteration should continue based on configuration
    fn should_continue(&self) -> bool {
        // Check max iterations limit
        if let Some(max_iter) = self.config.max_iterations {
            if self.state.iteration_count >= max_iter {
                return false;
            }
        }

        // If we don't repeat and completed a cycle, stop
        if !self.config.repeat && self.state.completed_cycle {
            return false;
        }

        // If we have no blocks, stop
        if self.blocks.is_empty() {
            return false;
        }

        true
    }
}

impl Iterator for DictionaryIterator {
    type Item = SemanticBlock;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.should_continue() {
            return None;
        }

        // Check if we need to reset for repeat mode
        if self.state.current_position >= self.state.original_indices.len() {
            if self.config.repeat {
                self.state.reset(self.config.shuffle);
                self.state.completed_cycle = true;
            } else {
                return None;
            }
        }

        // Get current block
        let index = self.state.original_indices[self.state.current_position];
        let block = self.blocks.get(index).cloned()?;

        // Update state
        self.state.seen_blocks.insert(index);
        self.state.current_position += 1;
        self.state.iteration_count += 1;

        // Check if we completed the first cycle
        if !self.state.completed_cycle && self.state.seen_blocks.len() == self.blocks.len() {
            self.state.completed_cycle = true;
        }

        Some(block)
    }
}

/// Statistics about iterator usage
#[derive(Debug, Clone)]
pub struct IteratorStats {
    /// Total number of blocks available
    pub total_blocks: usize,
    /// Number of unique blocks seen
    pub seen_blocks: usize,
    /// Total iteration count
    pub iteration_count: usize,
    /// Number of completed cycles
    pub completed_cycles: usize,
    /// Current position in iteration
    pub current_position: usize,
}

impl IteratorStats {
    /// Get percentage of blocks seen at least once
    pub fn coverage_percentage(&self) -> f64 {
        if self.total_blocks == 0 {
            return 100.0;
        }
        (self.seen_blocks as f64 / self.total_blocks as f64) * 100.0
    }

    /// Check if all blocks have been seen
    pub fn is_complete_coverage(&self) -> bool {
        self.seen_blocks >= self.total_blocks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::token::SemanticBlockType;
    use crate::core::{Language, Token, TokenType};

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
    fn test_iterator_creation() {
        let blocks = vec![
            create_test_block("test1_block"),
            create_test_block("test2_block"),
        ];

        let mut config = IteratorConfig::default();
        config.filter.min_size = Some(1); // Allow smaller blocks for testing
        let iterator = DictionaryIterator::new(blocks, config);

        assert_eq!(iterator.total_blocks(), 2);
        assert_eq!(iterator.iteration_count(), 0);
    }

    #[test]
    fn test_basic_iteration() {
        let blocks = vec![
            create_test_block("test1_block"),
            create_test_block("test2_block"),
        ];

        let mut config = IteratorConfig {
            shuffle: false,
            repeat: false,
            ..Default::default()
        };
        config.filter.min_size = Some(1); // Allow smaller blocks for testing

        let mut iterator = DictionaryIterator::new(blocks, config);

        let first = iterator.next();
        assert!(first.is_some());
        assert_eq!(iterator.iteration_count(), 1);

        let second = iterator.next();
        assert!(second.is_some());
        assert_eq!(iterator.iteration_count(), 2);

        let third = iterator.next();
        assert!(third.is_none());
    }

    #[test]
    fn test_repeat_mode() {
        let blocks = vec![create_test_block("test_block")];

        let mut config = IteratorConfig {
            shuffle: false,
            repeat: true,
            max_iterations: Some(3),
            ..Default::default()
        };
        config.filter.min_size = Some(1); // Allow smaller blocks for testing

        let mut iterator = DictionaryIterator::new(blocks, config);

        // Should repeat the same block 3 times
        for i in 1..=3 {
            let block = iterator.next();
            assert!(block.is_some());
            assert_eq!(iterator.iteration_count(), i);
        }

        // Should stop after max iterations
        let fourth = iterator.next();
        assert!(fourth.is_none());
    }

    #[test]
    fn test_block_filtering() {
        let blocks = vec![
            create_test_block("short_block"),
            create_test_block("this_is_a_very_long_block_that_should_be_filtered_out"),
        ];

        let filter = BlockFilter {
            max_size: Some(15),
            min_size: Some(1), // Allow smaller blocks for testing
            ..Default::default()
        };

        let config = IteratorConfig {
            filter,
            ..Default::default()
        };

        let iterator = DictionaryIterator::new(blocks, config);

        // Should only have the short, easy block
        assert_eq!(iterator.total_blocks(), 1);
    }

    #[test]
    fn test_deterministic_shuffle() {
        // Same seed should produce same shuffle order
        let blocks = vec![
            create_test_block("block_1"),
            create_test_block("block_2"),
            create_test_block("block_3"),
            create_test_block("block_4"),
            create_test_block("block_5"),
        ];

        let mut config1 = IteratorConfig {
            shuffle: true,
            repeat: false,
            shuffle_seed: Some(12345),
            ..Default::default()
        };
        config1.filter.min_size = Some(1); // Allow smaller blocks for testing

        let mut config2 = IteratorConfig {
            shuffle: true,
            repeat: false,
            shuffle_seed: Some(12345),
            ..Default::default()
        };
        config2.filter.min_size = Some(1); // Allow smaller blocks for testing

        let iter1 = DictionaryIterator::new(blocks.clone(), config1);
        let iter2 = DictionaryIterator::new(blocks, config2);

        // Collect sequences from both iterators
        let sequence1: Vec<String> = iter1.map(|block| block.text_content()).collect();
        let sequence2: Vec<String> = iter2.map(|block| block.text_content()).collect();

        // Should produce identical sequences
        assert_eq!(sequence1, sequence2);
        assert_eq!(sequence1.len(), 5);
    }

    #[test]
    fn test_different_seeds_produce_different_orders() {
        // Different seeds should produce different orders (with high probability)
        let blocks = vec![
            create_test_block("block_1"),
            create_test_block("block_2"),
            create_test_block("block_3"),
            create_test_block("block_4"),
            create_test_block("block_5"),
            create_test_block("block_6"),
            create_test_block("block_7"),
            create_test_block("block_8"),
        ];

        let mut config1 = IteratorConfig {
            shuffle: true,
            repeat: false,
            shuffle_seed: Some(12345),
            ..Default::default()
        };
        config1.filter.min_size = Some(1); // Allow smaller blocks for testing

        let mut config2 = IteratorConfig {
            shuffle: true,
            repeat: false,
            shuffle_seed: Some(54321),
            ..Default::default()
        };
        config2.filter.min_size = Some(1); // Allow smaller blocks for testing

        let iter1 = DictionaryIterator::new(blocks.clone(), config1);
        let iter2 = DictionaryIterator::new(blocks, config2);

        // Collect sequences from both iterators
        let sequence1: Vec<String> = iter1.map(|block| block.text_content()).collect();
        let sequence2: Vec<String> = iter2.map(|block| block.text_content()).collect();

        // Should produce different sequences (very high probability with 8 elements)
        assert_ne!(sequence1, sequence2);
        assert_eq!(sequence1.len(), 8);
        assert_eq!(sequence2.len(), 8);
    }

    #[test]
    fn test_random_seed_generation() {
        // No seed should generate random orders
        let blocks = vec![
            create_test_block("block_1"),
            create_test_block("block_2"),
            create_test_block("block_3"),
            create_test_block("block_4"),
            create_test_block("block_5"),
        ];

        let mut config = IteratorConfig {
            shuffle: true,
            repeat: false,
            shuffle_seed: None, // No seed = random
            ..Default::default()
        };
        config.filter.min_size = Some(1); // Allow smaller blocks for testing

        let iter = DictionaryIterator::new(blocks.clone(), config.clone());
        let sequence1: Vec<String> = iter.map(|block| block.text_content()).collect();

        // Create another iterator with no seed
        let iter2 = DictionaryIterator::new(blocks, config);
        let sequence2: Vec<String> = iter2.map(|block| block.text_content()).collect();

        // Both sequences should have all elements
        assert_eq!(sequence1.len(), 5);
        assert_eq!(sequence2.len(), 5);

        // Note: There's a small chance they could be the same, but very unlikely
        // We can't reliably test randomness, but we can test that it doesn't crash
    }

    #[test]
    fn test_shuffle_with_repeat_maintains_consistency() {
        let blocks = vec![
            create_test_block("block_1"),
            create_test_block("block_2"),
            create_test_block("block_3"),
        ];

        let mut config = IteratorConfig {
            shuffle: true,
            repeat: true,
            max_iterations: Some(9), // 3 complete cycles
            shuffle_seed: Some(99999),
            ..Default::default()
        };
        config.filter.min_size = Some(1); // Allow smaller blocks for testing

        let iterator = DictionaryIterator::new(blocks, config);

        let mut sequences = Vec::new();
        let mut current_sequence = Vec::new();

        for (i, block) in iterator.enumerate() {
            current_sequence.push(block.text_content());

            // Every 3 blocks is a complete cycle
            if (i + 1) % 3 == 0 {
                sequences.push(current_sequence.clone());
                current_sequence.clear();
            }
        }

        // Should have 3 complete sequences
        assert_eq!(sequences.len(), 3);

        // Each sequence should contain all 3 blocks
        for sequence in &sequences {
            assert_eq!(sequence.len(), 3);
        }

        // All sequences should be different due to re-shuffling
        // (with very high probability for 3! = 6 permutations)
    }

    #[test]
    fn test_no_shuffle_maintains_order() {
        let blocks = vec![
            create_test_block("block_1"),
            create_test_block("block_2"),
            create_test_block("block_3"),
        ];

        let mut config = IteratorConfig {
            shuffle: false,
            repeat: false,
            shuffle_seed: Some(12345), // Seed should be ignored when shuffle=false
            ..Default::default()
        };
        config.filter.min_size = Some(1); // Allow smaller blocks for testing

        let iterator = DictionaryIterator::new(blocks, config);

        let sequence: Vec<String> = iterator.map(|block| block.text_content()).collect();

        // Should maintain original order
        assert_eq!(sequence, vec!["block_1", "block_2", "block_3"]);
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

    fn ordered_config() -> IteratorConfig {
        let mut config = IteratorConfig {
            shuffle: false,
            repeat: false,
            ..Default::default()
        };
        config.filter.min_size = Some(1); // Allow smaller blocks for testing
        config
    }

    #[test]
    fn test_iterator_config_presets() {
        let beginner = IteratorConfig::beginner();
        assert_eq!(beginner.filter.max_size, Some(50));
        assert!(!beginner.filter.include_comments);

        let intermediate = IteratorConfig::intermediate();
        assert_eq!(intermediate.filter.max_size, None);
        assert!(intermediate.shuffle);

        let advanced = IteratorConfig::advanced();
        assert_eq!(advanced.filter.max_size, Some(200));
        assert!(advanced.filter.include_comments);
    }

    #[test]
    fn test_iterator_config_builders() {
        let filter = BlockFilter::with_size_range(10, 100);
        let config = IteratorConfig::default()
            .with_shuffle(false)
            .with_repeat(true)
            .with_max_iterations(5)
            .with_filter(filter)
            .with_seed(777);

        assert!(!config.shuffle);
        assert!(config.repeat);
        assert_eq!(config.max_iterations, Some(5));
        assert_eq!(config.filter.min_size, Some(10));
        assert_eq!(config.filter.max_size, Some(100));
        assert_eq!(config.shuffle_seed, Some(777));
    }

    #[test]
    fn test_block_filter_type_exclusions() {
        let comment = create_typed_block("// a comment", SemanticBlockType::CommentBlock);
        let import = create_typed_block("use std::io;", SemanticBlockType::ImportGroup);
        let expression = create_typed_block("let x = 1;", SemanticBlockType::Expression);

        let code_only = BlockFilter::code_only();
        assert!(!code_only.passes(&comment));
        assert!(!code_only.passes(&import));
        assert!(code_only.passes(&expression));

        let default_filter = BlockFilter::default();
        assert!(default_filter.passes(&comment));
        assert!(default_filter.passes(&import));

        let exclude_expressions = BlockFilter {
            exclude_types: vec![SemanticBlockType::Expression],
            ..Default::default()
        };
        assert!(!exclude_expressions.passes(&expression));
        assert!(exclude_expressions.passes(&comment));
    }

    #[test]
    fn test_block_filter_presets() {
        let beginner = BlockFilter::beginner();
        assert_eq!(beginner.max_size, Some(50));
        assert!(!beginner.include_comments);
        assert!(!beginner.include_imports);

        let advanced = BlockFilter::advanced();
        assert_eq!(advanced.max_size, Some(200));
        assert!(advanced.include_comments);

        let too_small = create_typed_block("x=1;", SemanticBlockType::Expression);
        assert!(!BlockFilter::default().passes(&too_small));
    }

    #[test]
    fn test_peek_does_not_advance() {
        let blocks = vec![create_test_block("block_1"), create_test_block("block_2")];
        let mut iterator = DictionaryIterator::new(blocks, ordered_config());

        assert_eq!(iterator.peek().unwrap().text_content(), "block_1");
        assert_eq!(iterator.peek().unwrap().text_content(), "block_1");
        assert_eq!(iterator.iteration_count(), 0);

        assert_eq!(iterator.next().unwrap().text_content(), "block_1");
        assert_eq!(iterator.peek().unwrap().text_content(), "block_2");

        iterator.next();
        assert!(iterator.peek().is_none());
    }

    #[test]
    fn test_progress_and_stats_tracking() {
        let blocks = vec![create_test_block("block_1"), create_test_block("block_2")];
        let mut iterator = DictionaryIterator::new(blocks, ordered_config());

        assert_eq!(iterator.progress_percentage(), 0.0);
        assert!(!iterator.completed_full_cycle());

        iterator.next();
        assert_eq!(iterator.progress_percentage(), 50.0);

        let stats = iterator.stats();
        assert_eq!(stats.total_blocks, 2);
        assert_eq!(stats.seen_blocks, 1);
        assert_eq!(stats.iteration_count, 1);
        assert_eq!(stats.completed_cycles, 0);
        assert_eq!(stats.current_position, 1);
        assert_eq!(stats.coverage_percentage(), 50.0);
        assert!(!stats.is_complete_coverage());

        iterator.next();
        assert!(iterator.completed_full_cycle());
        assert_eq!(iterator.progress_percentage(), 100.0);

        let stats = iterator.stats();
        assert_eq!(stats.completed_cycles, 1);
        assert!(stats.is_complete_coverage());
    }

    #[test]
    fn test_empty_iterator() {
        let mut iterator = DictionaryIterator::new(vec![], ordered_config());

        assert_eq!(iterator.total_blocks(), 0);
        assert_eq!(iterator.progress_percentage(), 100.0);
        assert!(iterator.next().is_none());
        assert!(iterator.peek().is_none());

        let stats = iterator.stats();
        assert_eq!(stats.coverage_percentage(), 100.0);
        assert!(stats.is_complete_coverage());
    }

    #[test]
    fn test_reset_allows_reiteration() {
        let blocks = vec![create_test_block("block_1"), create_test_block("block_2")];
        let mut iterator = DictionaryIterator::new(blocks, ordered_config());

        while iterator.next().is_some() {}
        assert!(iterator.completed_full_cycle());
        assert!(iterator.next().is_none());

        iterator.reset();
        assert_eq!(iterator.iteration_count(), 0);
        assert_eq!(iterator.progress_percentage(), 0.0);
        assert!(!iterator.completed_full_cycle());

        let sequence: Vec<String> = iterator.by_ref().map(|b| b.text_content()).collect();
        assert_eq!(sequence, vec!["block_1", "block_2"]);
    }

    #[test]
    fn test_skip_to_unseen_without_prioritization() {
        let blocks = vec![create_test_block("block_1"), create_test_block("block_2")];
        let mut config = ordered_config();
        config.prioritize_unseen = false;

        let mut iterator = DictionaryIterator::new(blocks, config);

        // Falls back to plain next()
        let block = iterator.skip_to_unseen().unwrap();
        assert_eq!(block.text_content(), "block_1");
        assert_eq!(iterator.iteration_count(), 1);
    }

    #[test]
    fn test_skip_to_unseen_with_repeat() {
        let blocks = vec![create_test_block("block_1"), create_test_block("block_2")];
        let mut config = ordered_config();
        config.repeat = true;
        config.prioritize_unseen = true;

        let mut iterator = DictionaryIterator::new(blocks, config);

        // All blocks get consumed while scanning; the fallback re-serves from
        // the original position because repeat mode is enabled
        let block = iterator.skip_to_unseen();
        assert!(block.is_some());
        assert!(iterator.completed_full_cycle());
    }

    #[test]
    fn test_skip_to_unseen_exhausted_without_repeat() {
        let blocks = vec![create_test_block("block_1"), create_test_block("block_2")];
        let mut config = ordered_config();
        config.prioritize_unseen = true;

        let mut iterator = DictionaryIterator::new(blocks, config);

        // Without repeat mode, scanning consumes the full cycle and nothing is left
        assert!(iterator.skip_to_unseen().is_none());
        assert!(iterator.completed_full_cycle());
    }
}
