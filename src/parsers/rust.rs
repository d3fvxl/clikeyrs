//! Rust language parser for extracting semantic blocks

use crate::core::token::{BlockDifficulty, SemanticBlockType};
use crate::core::{Language, SemanticBlock, Token, TokenType};
use crate::parsers::traits::{
    colors, HighlightStyle, LanguageParser, ParseConfig, ParseResult, ParseStats, SyntaxHighlighter,
};
use crate::Result;
use regex::Regex;

/// Rust-specific parser implementation
pub struct RustParser {
    /// Regex patterns for Rust syntax
    patterns: RustPatterns,
}

/// Compiled regex patterns for Rust parsing
struct RustPatterns {
    function_def: Regex,
    struct_def: Regex,
    enum_def: Regex,
    impl_block: Regex,
    trait_def: Regex,
    use_statement: Regex,
    #[allow(dead_code)]
    mod_statement: Regex,
    #[allow(dead_code)]
    let_binding: Regex,
    #[allow(dead_code)]
    const_def: Regex,
    #[allow(dead_code)]
    static_def: Regex,
    attribute: Regex,
    #[allow(dead_code)]
    single_line_comment: Regex,
    #[allow(dead_code)]
    multi_line_comment_start: Regex,
    #[allow(dead_code)]
    multi_line_comment_end: Regex,
    string_literal: Regex,
    char_literal: Regex,
    number_literal: Regex,
    keywords: Regex,
    identifier: Regex,
    operator: Regex,
}

impl RustPatterns {
    fn new() -> Result<Self> {
        Ok(Self {
            function_def: Regex::new(r"\b(?:pub\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+(\w+)")?,
            struct_def: Regex::new(r"\b(?:pub\s+)?struct\s+(\w+)")?,
            enum_def: Regex::new(r"\b(?:pub\s+)?enum\s+(\w+)")?,
            impl_block: Regex::new(
                r"\bimpl\s*(?:<[^>]*>)?\s*(?:\w+\s*(?:<[^>]*>)?\s+for\s+)?(\w+)",
            )?,
            trait_def: Regex::new(r"\b(?:pub\s+)?trait\s+(\w+)")?,
            use_statement: Regex::new(r"\buse\s+([^;]+);")?,
            mod_statement: Regex::new(r"\b(?:pub\s+)?mod\s+(\w+)")?,
            let_binding: Regex::new(r"\blet\s+(?:mut\s+)?(\w+)")?,
            const_def: Regex::new(r"\b(?:pub\s+)?const\s+(\w+)")?,
            static_def: Regex::new(r"\b(?:pub\s+)?static\s+(?:mut\s+)?(\w+)")?,
            attribute: Regex::new(r"#\[([^\]]+)\]")?,
            single_line_comment: Regex::new(r"//.*$")?,
            multi_line_comment_start: Regex::new(r"/\*")?,
            multi_line_comment_end: Regex::new(r"\*/")?,
            string_literal: Regex::new(r#""(?:[^"\\]|\\.)*""#)?,
            char_literal: Regex::new(r"'(?:[^'\\]|\\.)'")?,
            number_literal: Regex::new(
                r"\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?(?:f32|f64|i8|i16|i32|i64|i128|isize|u8|u16|u32|u64|u128|usize)?\b",
            )?,
            keywords: Regex::new(
                r"\b(?:fn|let|mut|const|static|struct|enum|impl|trait|for|while|loop|if|else|match|return|break|continue|pub|mod|use|as|where|unsafe|async|await|move|ref|in|crate|self|Self|super|type|dyn)\b",
            )?,
            identifier: Regex::new(r"\b[a-zA-Z_][a-zA-Z0-9_]*\b")?,
            operator: Regex::new(r"[+\-*/%=!<>&|^~?:;,.(){}\[\]]")?,
        })
    }
}

impl Default for RustParser {
    fn default() -> Self {
        Self::new()
    }
}

impl RustParser {
    /// Create a new Rust parser
    pub fn new() -> Self {
        Self {
            patterns: RustPatterns::new().expect("Failed to compile Rust regex patterns"),
        }
    }

    /// Check if a line contains a function definition
    fn is_function_definition(&self, line: &str) -> bool {
        self.patterns.function_def.is_match(line)
    }

    /// Check if a line contains a struct definition
    fn is_struct_definition(&self, line: &str) -> bool {
        self.patterns.struct_def.is_match(line)
    }

    /// Check if a line contains an enum definition
    fn is_enum_definition(&self, line: &str) -> bool {
        self.patterns.enum_def.is_match(line)
    }

    /// Check if a line contains an impl block
    fn is_impl_block(&self, line: &str) -> bool {
        self.patterns.impl_block.is_match(line)
    }

    /// Check if a line contains a trait definition
    fn is_trait_definition(&self, line: &str) -> bool {
        self.patterns.trait_def.is_match(line)
    }

    /// Check if a line is a use statement
    fn is_use_statement(&self, line: &str) -> bool {
        self.patterns.use_statement.is_match(line)
    }

    /// Find matching closing brace for an opening brace
    fn find_matching_brace(&self, lines: &[&str], start_line: usize) -> Option<usize> {
        let mut brace_count = 0;
        let mut found_opening = false;

        for (i, line) in lines.iter().enumerate().skip(start_line) {
            for ch in line.chars() {
                match ch {
                    '{' => {
                        brace_count += 1;
                        found_opening = true;
                    }
                    '}' => {
                        if found_opening {
                            brace_count -= 1;
                            if brace_count == 0 {
                                return Some(i);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        None
    }

    /// Extract a complete block (function, struct, impl, etc.)
    fn extract_block(
        &self,
        lines: &[&str],
        start_line: usize,
        _block_type: SemanticBlockType,
    ) -> Option<(Vec<Token>, usize)> {
        let end_line = if line_ends_with_semicolon_or_brace(lines[start_line]) {
            // Single line declaration
            start_line
        } else {
            // Multi-line block
            self.find_matching_brace(lines, start_line)
                .unwrap_or(start_line)
        };

        let mut tokens = Vec::new();
        for (i, line) in lines
            .iter()
            .enumerate()
            .skip(start_line)
            .take(end_line - start_line + 1)
        {
            let mut line_tokens = self.tokenize_line(line, i + 1).ok()?;
            tokens.append(&mut line_tokens);
        }

        if !tokens.is_empty() {
            Some((tokens, end_line))
        } else {
            None
        }
    }

    /// Determine the difficulty of a block based on its content
    fn assess_block_difficulty(&self, tokens: &[Token]) -> BlockDifficulty {
        let content_indicators = tokens
            .iter()
            .map(|t| t.content.as_str())
            .collect::<Vec<_>>();
        let total_chars: usize = tokens.iter().map(|t| t.len()).sum();

        // Check for advanced features
        let has_advanced_features = content_indicators.iter().any(|&content| {
            matches!(
                content,
                "unsafe"
                    | "async"
                    | "await"
                    | "dyn"
                    | "impl"
                    | "trait"
                    | "where"
                    | "move"
                    | "'static"
                    | "Box"
                    | "Rc"
                    | "Arc"
            )
        });

        let has_complex_generics = content_indicators
            .iter()
            .any(|&content| content.contains('<') && content.contains('>'));

        let has_lifetimes = content_indicators
            .iter()
            .any(|&content| content.starts_with('\'') && content.len() > 1);

        // Assess difficulty
        match (
            total_chars,
            has_advanced_features,
            has_complex_generics,
            has_lifetimes,
        ) {
            (chars, true, _, _) if chars > 100 => BlockDifficulty::Expert,
            (chars, _, true, true) if chars > 80 => BlockDifficulty::Expert,
            (chars, true, _, _) if chars > 50 => BlockDifficulty::Hard,
            (chars, _, true, _) if chars > 60 => BlockDifficulty::Hard,
            (chars, _, _, true) if chars > 40 => BlockDifficulty::Hard,
            (chars, _, _, _) if chars > 80 => BlockDifficulty::Medium,
            (chars, _, _, _) if chars > 30 => BlockDifficulty::Medium,
            _ => BlockDifficulty::Easy,
        }
    }
}

impl LanguageParser for RustParser {
    fn supported_language(&self) -> Language {
        Language::Rust
    }

    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult> {
        let lines: Vec<&str> = source.lines().collect();
        let mut all_tokens = Vec::new();
        let mut blocks = Vec::new();
        let mut stats = ParseStats::new();

        stats.total_lines = lines.len();

        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim();

            // Skip empty lines
            if line.is_empty() {
                i += 1;
                continue;
            }

            // Handle different types of constructs
            let (block_tokens, block_type, end_line) = if self.is_function_definition(line) {
                if let Some((tokens, end)) =
                    self.extract_block(&lines, i, SemanticBlockType::FunctionDefinition)
                {
                    (tokens, SemanticBlockType::FunctionDefinition, end)
                } else {
                    i += 1;
                    continue;
                }
            } else if self.is_struct_definition(line)
                || self.is_enum_definition(line)
                || self.is_impl_block(line)
                || self.is_trait_definition(line)
            {
                if let Some((tokens, end)) =
                    self.extract_block(&lines, i, SemanticBlockType::TypeDefinition)
                {
                    (tokens, SemanticBlockType::TypeDefinition, end)
                } else {
                    i += 1;
                    continue;
                }
            } else if self.is_use_statement(line) {
                // Group consecutive use statements
                let mut use_tokens = Vec::new();
                let _start_line = i;
                while i < lines.len() && self.is_use_statement(lines[i].trim()) {
                    if let Ok(mut tokens) = self.tokenize_line(lines[i], i + 1) {
                        use_tokens.append(&mut tokens);
                    }
                    i += 1;
                }
                i -= 1; // Adjust because we'll increment at the end of loop

                if config.include_imports && !use_tokens.is_empty() {
                    (use_tokens, SemanticBlockType::ImportGroup, i)
                } else {
                    i += 1;
                    continue;
                }
            } else if line.starts_with("//") || line.starts_with("/*") {
                // Handle comments
                if !config.include_comments {
                    i += 1;
                    continue;
                }

                let mut comment_tokens = Vec::new();
                if line.starts_with("/*") && !line.ends_with("*/") {
                    // Multi-line comment
                    let _start_line = i;
                    while i < lines.len() {
                        if let Ok(mut tokens) = self.tokenize_line(lines[i], i + 1) {
                            comment_tokens.append(&mut tokens);
                        }
                        if lines[i].contains("*/") {
                            break;
                        }
                        i += 1;
                    }
                    (comment_tokens, SemanticBlockType::CommentBlock, i)
                } else {
                    // Single line comment or complete multi-line comment
                    if let Ok(tokens) = self.tokenize_line(line, i + 1) {
                        comment_tokens = tokens;
                    }
                    (comment_tokens, SemanticBlockType::CommentBlock, i)
                }
            } else {
                // Regular expression or statement
                if let Ok(tokens) = self.tokenize_line(line, i + 1) {
                    (tokens, SemanticBlockType::Expression, i)
                } else {
                    i += 1;
                    continue;
                }
            };

            if !block_tokens.is_empty() {
                let difficulty = self.assess_block_difficulty(&block_tokens);
                let block = SemanticBlock::new(block_tokens.clone(), block_type, difficulty);

                // Split block if too large
                if block.char_count() > config.max_block_size {
                    let chunks = block.split_into_chunks(config.max_block_size);
                    stats.blocks_split += chunks.len().saturating_sub(1);
                    blocks.extend(chunks);
                } else if block.char_count() >= config.min_block_size {
                    blocks.push(block);
                }

                stats.blocks_created += 1;
                stats.tokens_extracted += block_tokens.len();
                all_tokens.extend(block_tokens);
            }

            i = end_line + 1;
        }

        Ok(ParseResult {
            blocks,
            tokens: all_tokens,
            language: Language::Rust,
            stats,
        })
    }

    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut pos = 0;

        while pos < line.len() {
            let remaining = &line[pos..];

            // Skip whitespace
            if let Some(ch) = remaining.chars().next() {
                if ch.is_whitespace() {
                    pos += ch.len_utf8();
                    continue;
                }
            }

            // Try to match different token types at the beginning of remaining text
            let (token_content, token_type, advance) = if remaining.starts_with("//") {
                // Handle single line comment
                (remaining.to_string(), TokenType::Comment, remaining.len())
            } else if let Some(mat) = self.patterns.string_literal.find(remaining) {
                if mat.start() == 0 {
                    (mat.as_str().to_string(), TokenType::Literal, mat.end())
                } else {
                    // Check other patterns first
                    try_other_patterns(remaining, &self.patterns)
                }
            } else if let Some(mat) = self.patterns.char_literal.find(remaining) {
                if mat.start() == 0 {
                    (mat.as_str().to_string(), TokenType::Literal, mat.end())
                } else {
                    try_other_patterns(remaining, &self.patterns)
                }
            } else if let Some(mat) = self.patterns.number_literal.find(remaining) {
                if mat.start() == 0 {
                    (mat.as_str().to_string(), TokenType::Literal, mat.end())
                } else {
                    try_other_patterns(remaining, &self.patterns)
                }
            } else if let Some(mat) = self.patterns.attribute.find(remaining) {
                if mat.start() == 0 {
                    (mat.as_str().to_string(), TokenType::Attribute, mat.end())
                } else {
                    try_other_patterns(remaining, &self.patterns)
                }
            } else if let Some(mat) = self.patterns.keywords.find(remaining) {
                if mat.start() == 0 {
                    (mat.as_str().to_string(), TokenType::Keyword, mat.end())
                } else {
                    try_other_patterns(remaining, &self.patterns)
                }
            } else {
                try_other_patterns(remaining, &self.patterns)
            };

            if !token_content.trim().is_empty() {
                let token = Token::new(token_content, token_type, line_number, pos, Language::Rust);
                tokens.push(token);
            }

            pos += advance;
        }

        Ok(tokens)
    }

    fn group_into_blocks(
        &self,
        _tokens: Vec<Token>,
        _config: &ParseConfig,
    ) -> Result<Vec<SemanticBlock>> {
        // This is handled in parse_source for Rust parser
        // as we need to analyze line structure
        Ok(vec![])
    }
}

impl SyntaxHighlighter for RustParser {
    fn highlight_token(&self, token: &Token) -> HighlightStyle {
        match token.token_type {
            TokenType::Keyword => HighlightStyle::fg(colors::BLUE).bold(),
            TokenType::Function => HighlightStyle::fg(colors::YELLOW),
            TokenType::Type => HighlightStyle::fg(colors::CYAN),
            TokenType::Literal => HighlightStyle::fg(colors::GREEN),
            TokenType::Comment => HighlightStyle::fg(colors::BRIGHT_BLACK).italic(),
            TokenType::Attribute => HighlightStyle::fg(colors::MAGENTA),
            TokenType::Operator => HighlightStyle::fg(colors::WHITE),
            TokenType::Identifier => HighlightStyle::fg(colors::WHITE),
            _ => HighlightStyle::default(),
        }
    }
}

/// Helper function to try other patterns when primary patterns don't match at start
fn try_other_patterns(remaining: &str, patterns: &RustPatterns) -> (String, TokenType, usize) {
    // Try keywords first (they are also valid identifiers, so check them before identifier pattern)
    if let Some(mat) = patterns.keywords.find(remaining) {
        if mat.start() == 0 {
            return (mat.as_str().to_string(), TokenType::Keyword, mat.end());
        }
    }

    // Try identifier pattern
    if let Some(mat) = patterns.identifier.find(remaining) {
        if mat.start() == 0 {
            return (mat.as_str().to_string(), TokenType::Identifier, mat.end());
        }
    }

    // Try operator pattern
    if let Some(mat) = patterns.operator.find(remaining) {
        if mat.start() == 0 {
            return (mat.as_str().to_string(), TokenType::Operator, mat.end());
        }
    }

    // Fallback: take next character as operator
    if let Some(ch) = remaining.chars().next() {
        (ch.to_string(), TokenType::Operator, ch.len_utf8())
    } else {
        (String::new(), TokenType::Operator, 0)
    }
}

/// Helper function to check if a line ends with semicolon or brace
fn line_ends_with_semicolon_or_brace(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.ends_with(';') || trimmed.ends_with('{')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::traits::ParseConfig;

    #[test]
    fn test_rust_parser_creation() {
        let parser = RustParser::new();
        assert_eq!(parser.supported_language(), Language::Rust);
    }

    #[test]
    fn test_function_detection() {
        let parser = RustParser::new();
        assert!(parser.is_function_definition("fn main() {"));
        assert!(parser.is_function_definition("pub fn test() -> i32 {"));
        assert!(parser.is_function_definition("async fn async_func() {"));
        assert!(!parser.is_function_definition("let x = 5;"));
    }

    #[test]
    fn test_tokenize_simple_line() {
        let parser = RustParser::new();
        let tokens = parser.tokenize_line("let x = 42;", 1).unwrap();

        assert!(tokens.len() >= 4); // let, x, =, 42
        assert_eq!(tokens[0].content, "let");
        assert_eq!(tokens[0].token_type, TokenType::Keyword);
    }

    #[test]
    fn test_parse_simple_function() {
        let parser = RustParser::new();
        let source = r#"
fn main() {
    println!("Hello, world!");
}
"#;

        let config = ParseConfig::default();
        let result = parser.parse_source(source, config).unwrap();

        assert!(!result.blocks.is_empty());
        assert_eq!(result.language, Language::Rust);
    }
}
