//! Traits and configuration for language parsers

use crate::core::{Language, SemanticBlock, Token};
use crate::Result;

/// Block granularity levels for AST parsing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockGranularity {
    /// Individual statements
    Statement,
    /// Expression groups
    Expression,
    /// Complete functions
    Function,
    /// Module-level constructs
    Module,
}

impl Default for BlockGranularity {
    fn default() -> Self {
        BlockGranularity::Function
    }
}

/// Configuration for parsing operations
#[derive(Debug, Clone)]
pub struct ParseConfig {
    /// Maximum size for individual semantic blocks
    pub max_block_size: usize,
    /// Whether to include comments in parsing
    pub include_comments: bool,
    /// Whether to include import statements
    pub include_imports: bool,
    /// Whether to extract detailed token descriptions
    pub extract_descriptions: bool,
    /// Minimum block size (blocks smaller than this will be grouped)
    pub min_block_size: usize,

    // AST-specific options (AST is always enabled for supported languages)
    /// Block granularity level for AST parsing
    pub block_granularity: BlockGranularity,
    /// Preserve function signatures as separate blocks
    pub preserve_signatures: bool,
    /// Extract method chains as practice blocks
    pub extract_method_chains: bool,
    /// Enable semantic grouping of related constructs
    pub semantic_grouping: bool,
}

impl ParseConfig {
    /// Create a new parse configuration with defaults
    pub fn new() -> Self {
        Self {
            max_block_size: 200,
            include_comments: true,
            include_imports: true,
            extract_descriptions: true,
            min_block_size: 15,
            block_granularity: BlockGranularity::default(),
            preserve_signatures: true,
            extract_method_chains: false,
            semantic_grouping: true,
        }
    }

    /// Create a configuration optimized for beginners (smaller blocks)
    pub fn beginner() -> Self {
        Self {
            max_block_size: 120,
            include_comments: false,
            include_imports: false,
            extract_descriptions: true,
            min_block_size: 10,
            block_granularity: BlockGranularity::Statement,
            preserve_signatures: true,
            extract_method_chains: false,
            semantic_grouping: false,
        }
    }

    /// Create a configuration optimized for intermediate users
    pub fn intermediate() -> Self {
        Self::new()
    }

    /// Create a configuration optimized for advanced users (larger blocks)
    pub fn advanced() -> Self {
        Self {
            max_block_size: 300,
            include_comments: true,
            include_imports: true,
            extract_descriptions: true,
            min_block_size: 20,
            block_granularity: BlockGranularity::Module,
            preserve_signatures: false, // Advanced users practice complete functions
            extract_method_chains: true,
            semantic_grouping: true,
        }
    }

    /// Set maximum block size
    pub fn with_max_block_size(mut self, size: usize) -> Self {
        self.max_block_size = size;
        self
    }

    /// Set whether to include comments
    pub fn with_comments(mut self, include: bool) -> Self {
        self.include_comments = include;
        self
    }

    /// Set whether to include imports
    pub fn with_imports(mut self, include: bool) -> Self {
        self.include_imports = include;
        self
    }

    /// Set minimum block size
    pub fn with_min_block_size(mut self, size: usize) -> Self {
        self.min_block_size = size;
        self
    }

    /// Set block granularity for AST parsing
    pub fn with_granularity(mut self, granularity: BlockGranularity) -> Self {
        self.block_granularity = granularity;
        self
    }

    /// Set whether to preserve signatures as separate blocks
    pub fn with_preserve_signatures(mut self, preserve: bool) -> Self {
        self.preserve_signatures = preserve;
        self
    }

    /// Set whether to extract method chains
    pub fn with_method_chains(mut self, extract: bool) -> Self {
        self.extract_method_chains = extract;
        self
    }

    /// Set whether to enable semantic grouping
    pub fn with_semantic_grouping(mut self, enabled: bool) -> Self {
        self.semantic_grouping = enabled;
        self
    }
}

impl Default for ParseConfig {
    fn default() -> Self {
        Self::intermediate()
    }
}

/// Result of parsing a file or source code
#[derive(Debug, Clone)]
pub struct ParseResult {
    /// The semantic blocks extracted from the source
    pub blocks: Vec<SemanticBlock>,
    /// All individual tokens found (for detailed analysis)
    pub tokens: Vec<Token>,
    /// The programming language that was parsed
    pub language: Language,
    /// Statistics about the parsing operation
    pub stats: ParseStats,
}

/// Statistics about a parsing operation
#[derive(Debug, Clone)]
pub struct ParseStats {
    /// Total number of lines processed
    pub total_lines: usize,
    /// Number of semantic blocks created
    pub blocks_created: usize,
    /// Number of tokens extracted
    pub tokens_extracted: usize,
    /// Number of blocks that were split due to size limits
    pub blocks_split: usize,
    /// Number of small blocks that were merged
    pub blocks_merged: usize,
}

impl ParseStats {
    pub fn new() -> Self {
        Self {
            total_lines: 0,
            blocks_created: 0,
            tokens_extracted: 0,
            blocks_split: 0,
            blocks_merged: 0,
        }
    }
}

impl Default for ParseStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for language-specific parsers
pub trait LanguageParser: Send + Sync {
    /// Get the language this parser supports
    fn supported_language(&self) -> Language;

    /// Parse a file and extract semantic blocks
    fn parse_file(&self, path: &std::path::Path, config: ParseConfig) -> Result<ParseResult> {
        let content = std::fs::read_to_string(path)?;
        self.parse_source(&content, config)
    }

    /// Parse source code and extract semantic blocks
    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult>;

    /// Extract tokens from a single line of code
    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<Token>>;

    /// Group tokens into semantic blocks
    fn group_into_blocks(
        &self,
        tokens: Vec<Token>,
        config: &ParseConfig,
    ) -> Result<Vec<SemanticBlock>>;

    /// Validate that a semantic block is well-formed
    fn validate_block(&self, block: &SemanticBlock) -> bool {
        !block.tokens.is_empty() && block.start_line <= block.end_line
    }

    /// Get parser-specific configuration recommendations
    fn recommended_config(&self) -> ParseConfig {
        ParseConfig::new()
    }

    /// Check if the parser can handle a specific file extension
    fn supports_extension(&self, extension: &str) -> bool {
        extension == self.supported_language().extension()
    }

    /// Get a human-readable name for this parser
    fn name(&self) -> &'static str {
        self.supported_language().name()
    }
}

/// Trait for parsers that can provide syntax highlighting hints
pub trait SyntaxHighlighter {
    /// Get color/style information for a token
    fn highlight_token(&self, token: &Token) -> HighlightStyle;
}

/// Style information for syntax highlighting
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightStyle {
    /// Foreground color (ANSI color code)
    pub fg_color: Option<u8>,
    /// Background color (ANSI color code)
    pub bg_color: Option<u8>,
    /// Text styling flags
    pub style: TextStyle,
}

bitflags::bitflags! {
    /// Text styling options
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TextStyle: u8 {
        const NONE = 0;
        const BOLD = 1;
        const ITALIC = 2;
        const UNDERLINE = 4;
        const STRIKETHROUGH = 8;
    }
}

impl HighlightStyle {
    /// Create a new highlight style with foreground color
    pub fn fg(color: u8) -> Self {
        Self {
            fg_color: Some(color),
            bg_color: None,
            style: TextStyle::NONE,
        }
    }

    /// Create a new highlight style with background color
    pub fn bg(color: u8) -> Self {
        Self {
            fg_color: None,
            bg_color: Some(color),
            style: TextStyle::NONE,
        }
    }

    /// Add bold styling
    pub fn bold(mut self) -> Self {
        self.style |= TextStyle::BOLD;
        self
    }

    /// Add italic styling
    pub fn italic(mut self) -> Self {
        self.style |= TextStyle::ITALIC;
        self
    }

    /// Convert to ANSI escape sequence
    pub fn to_ansi(&self) -> String {
        let mut codes = Vec::new();

        if let Some(fg) = self.fg_color {
            codes.push(format!("38;5;{}", fg));
        }

        if let Some(bg) = self.bg_color {
            codes.push(format!("48;5;{}", bg));
        }

        if self.style.contains(TextStyle::BOLD) {
            codes.push("1".to_string());
        }

        if self.style.contains(TextStyle::ITALIC) {
            codes.push("3".to_string());
        }

        if self.style.contains(TextStyle::UNDERLINE) {
            codes.push("4".to_string());
        }

        if codes.is_empty() {
            String::new()
        } else {
            format!("\x1b[{}m", codes.join(";"))
        }
    }
}

impl Default for HighlightStyle {
    fn default() -> Self {
        Self {
            fg_color: None,
            bg_color: None,
            style: TextStyle::NONE,
        }
    }
}

/// Common ANSI colors for syntax highlighting
pub mod colors {
    pub const BLACK: u8 = 0;
    pub const RED: u8 = 1;
    pub const GREEN: u8 = 2;
    pub const YELLOW: u8 = 3;
    pub const BLUE: u8 = 4;
    pub const MAGENTA: u8 = 5;
    pub const CYAN: u8 = 6;
    pub const WHITE: u8 = 7;

    // Bright colors
    pub const BRIGHT_BLACK: u8 = 8;
    pub const BRIGHT_RED: u8 = 9;
    pub const BRIGHT_GREEN: u8 = 10;
    pub const BRIGHT_YELLOW: u8 = 11;
    pub const BRIGHT_BLUE: u8 = 12;
    pub const BRIGHT_MAGENTA: u8 = 13;
    pub const BRIGHT_CYAN: u8 = 14;
    pub const BRIGHT_WHITE: u8 = 15;
}
