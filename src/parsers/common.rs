//! Common parser implementation for languages without specific parsers

use crate::core::token::{BlockDifficulty, SemanticBlockType};
use crate::core::{Language, SemanticBlock, Token, TokenType};
use crate::parsers::traits::{
    colors, HighlightStyle, LanguageParser, ParseConfig, ParseResult, ParseStats, SyntaxHighlighter,
};
use crate::Result;
use regex::Regex;

/// Common parser that provides basic parsing for any programming language
pub struct CommonParser {
    /// The language this parser is handling
    language: Language,
    /// Basic regex patterns for common programming constructs
    patterns: CommonPatterns,
}

/// Basic regex patterns that work across many programming languages
struct CommonPatterns {
    single_line_comment: Regex,
    #[allow(dead_code)]
    multi_line_comment: Regex,
    string_literal: Regex,
    number_literal: Regex,
    identifier: Regex,
    operator: Regex,
    #[allow(dead_code)]
    brace_open: Regex,
    #[allow(dead_code)]
    brace_close: Regex,
}

impl CommonPatterns {
    fn new() -> Result<Self> {
        Ok(Self {
            single_line_comment: Regex::new(r"//.*$|#.*$")?,
            multi_line_comment: Regex::new(r"/\*[\s\S]*?\*/")?,
            string_literal: Regex::new(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#)?,
            number_literal: Regex::new(r"\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b")?,
            identifier: Regex::new(r"\b[a-zA-Z_][a-zA-Z0-9_]*\b")?,
            operator: Regex::new(r"[+\-*/%=!<>&|^~?:;,.(){}\[\]]")?,
            brace_open: Regex::new(r"[{(\[]")?,
            brace_close: Regex::new(r"[})\]]")?,
        })
    }
}

impl CommonParser {
    /// Create a new common parser for the specified language
    pub fn new(language: Language) -> Self {
        Self {
            language,
            patterns: CommonPatterns::new().expect("Failed to compile common regex patterns"),
        }
    }

    /// Detect the likely type of a line based on common patterns
    fn classify_line(&self, line: &str) -> LineType {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            return LineType::Empty;
        }

        // Check for comments
        if trimmed.starts_with("//") || trimmed.starts_with("#") || trimmed.starts_with("/*") {
            return LineType::Comment;
        }

        // Check for imports/includes (common patterns)
        if trimmed.starts_with("import ")
            || trimmed.starts_with("from ")
            || trimmed.starts_with("include ")
            || trimmed.starts_with("using ")
            || trimmed.starts_with("use ")
        {
            return LineType::Import;
        }

        // Check for function-like definitions
        if contains_function_keywords(trimmed) {
            return LineType::Function;
        }

        // Check for type definitions
        if contains_type_keywords(trimmed) {
            return LineType::Type;
        }

        // Check for control flow
        if contains_control_keywords(trimmed) {
            return LineType::Control;
        }

        // Check for declarations/assignments
        if contains_declaration_keywords(trimmed) || trimmed.contains('=') {
            return LineType::Declaration;
        }

        LineType::Expression
    }

    /// Find matching closing delimiter
    fn find_matching_delimiter(
        &self,
        lines: &[&str],
        start_line: usize,
        open_char: char,
        close_char: char,
    ) -> Option<usize> {
        let mut depth = 0;
        let mut found_opening = false;

        for (i, line) in lines.iter().enumerate().skip(start_line) {
            for ch in line.chars() {
                if ch == open_char {
                    depth += 1;
                    found_opening = true;
                } else if ch == close_char && found_opening {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i);
                    }
                }
            }
        }

        None
    }

    /// Group consecutive lines of the same type
    fn group_similar_lines(
        &self,
        lines: &[&str],
        start: usize,
        line_type: LineType,
    ) -> (Vec<Token>, usize) {
        let mut tokens = Vec::new();
        let mut end = start;

        for (i, line) in lines.iter().enumerate().skip(start) {
            if self.classify_line(line) == line_type || line.trim().is_empty() {
                if let Ok(mut line_tokens) = self.tokenize_line(line, i + 1) {
                    tokens.append(&mut line_tokens);
                }
                end = i;
            } else {
                break;
            }
        }

        (tokens, end)
    }

    /// Assess difficulty based on common complexity indicators
    fn assess_difficulty(&self, tokens: &[Token]) -> BlockDifficulty {
        let total_chars: usize = tokens.iter().map(|t| t.len()).sum();
        let has_complex_operators = tokens.iter().any(|t| {
            matches!(t.token_type, TokenType::Operator)
                && (t.content.len() > 1 || t.content.contains("=>") || t.content.contains("->"))
        });

        let identifier_count = tokens
            .iter()
            .filter(|t| t.token_type == TokenType::Identifier)
            .count();
        let operator_count = tokens
            .iter()
            .filter(|t| t.token_type == TokenType::Operator)
            .count();

        // Simple heuristic for complexity
        let complexity_score = total_chars
            + (identifier_count * 2)
            + (operator_count * 3)
            + if has_complex_operators { 20 } else { 0 };

        match complexity_score {
            0..=30 => BlockDifficulty::Easy,
            31..=80 => BlockDifficulty::Medium,
            81..=150 => BlockDifficulty::Hard,
            _ => BlockDifficulty::Expert,
        }
    }
}

impl LanguageParser for CommonParser {
    fn supported_language(&self) -> Language {
        self.language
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

            if line.is_empty() {
                i += 1;
                continue;
            }

            let line_type = self.classify_line(line);

            let (block_tokens, block_type, end_line) = match line_type {
                LineType::Empty => {
                    i += 1;
                    continue;
                }
                LineType::Comment => {
                    if !config.include_comments {
                        i += 1;
                        continue;
                    }
                    let (tokens, end) = self.group_similar_lines(&lines, i, LineType::Comment);
                    (tokens, SemanticBlockType::CommentBlock, end)
                }
                LineType::Import => {
                    if !config.include_imports {
                        i += 1;
                        continue;
                    }
                    let (tokens, end) = self.group_similar_lines(&lines, i, LineType::Import);
                    (tokens, SemanticBlockType::ImportGroup, end)
                }
                LineType::Function => {
                    // Try to find the complete function block
                    if let Some(end) = self.find_matching_delimiter(&lines, i, '{', '}') {
                        let mut tokens = Vec::new();
                        for (line_idx, line) in lines.iter().enumerate().skip(i).take(end - i + 1) {
                            if let Ok(mut line_tokens) = self.tokenize_line(line, line_idx + 1) {
                                tokens.append(&mut line_tokens);
                            }
                        }
                        (tokens, SemanticBlockType::FunctionDefinition, end)
                    } else {
                        // Single line function or incomplete
                        let tokens = self.tokenize_line(line, i + 1)?;
                        (tokens, SemanticBlockType::Expression, i)
                    }
                }
                LineType::Type => {
                    if let Some(end) = self.find_matching_delimiter(&lines, i, '{', '}') {
                        let mut tokens = Vec::new();
                        for (line_idx, line) in lines.iter().enumerate().skip(i).take(end - i + 1) {
                            if let Ok(mut line_tokens) = self.tokenize_line(line, line_idx + 1) {
                                tokens.append(&mut line_tokens);
                            }
                        }
                        (tokens, SemanticBlockType::TypeDefinition, end)
                    } else {
                        let tokens = self.tokenize_line(line, i + 1)?;
                        (tokens, SemanticBlockType::Expression, i)
                    }
                }
                LineType::Control => {
                    if let Some(end) = self.find_matching_delimiter(&lines, i, '{', '}') {
                        let mut tokens = Vec::new();
                        for (line_idx, line) in lines.iter().enumerate().skip(i).take(end - i + 1) {
                            if let Ok(mut line_tokens) = self.tokenize_line(line, line_idx + 1) {
                                tokens.append(&mut line_tokens);
                            }
                        }
                        (tokens, SemanticBlockType::ControlFlow, end)
                    } else {
                        let tokens = self.tokenize_line(line, i + 1)?;
                        (tokens, SemanticBlockType::Expression, i)
                    }
                }
                LineType::Declaration => {
                    let (tokens, end) = self.group_similar_lines(&lines, i, LineType::Declaration);
                    (tokens, SemanticBlockType::DeclarationGroup, end)
                }
                LineType::Expression => {
                    let tokens = self.tokenize_line(line, i + 1)?;
                    (tokens, SemanticBlockType::Expression, i)
                }
            };

            if !block_tokens.is_empty() {
                let difficulty = self.assess_difficulty(&block_tokens);
                let block = SemanticBlock::new(block_tokens.clone(), block_type, difficulty);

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
            language: self.language,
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

            // Try to match patterns at the beginning of remaining text
            let (token_content, token_type, advance) =
                if remaining.starts_with("//") || remaining.starts_with("#") {
                    // Handle single line comment
                    if let Some(mat) = self.patterns.single_line_comment.find(remaining) {
                        if mat.start() == 0 {
                            (mat.as_str().to_string(), TokenType::Comment, mat.end())
                        } else {
                            try_other_common_patterns(remaining, &self.patterns)
                        }
                    } else {
                        try_other_common_patterns(remaining, &self.patterns)
                    }
                } else if let Some(mat) = self.patterns.string_literal.find(remaining) {
                    if mat.start() == 0 {
                        (mat.as_str().to_string(), TokenType::Literal, mat.end())
                    } else {
                        try_other_common_patterns(remaining, &self.patterns)
                    }
                } else if let Some(mat) = self.patterns.number_literal.find(remaining) {
                    if mat.start() == 0 {
                        (mat.as_str().to_string(), TokenType::Literal, mat.end())
                    } else {
                        try_other_common_patterns(remaining, &self.patterns)
                    }
                } else {
                    try_other_common_patterns(remaining, &self.patterns)
                };

            if !token_content.trim().is_empty() {
                let token = Token::new(token_content, token_type, line_number, pos, self.language);
                tokens.push(token);
            }

            pos += advance;
        }

        Ok(tokens)
    }

    fn group_into_blocks(
        &self,
        tokens: Vec<Token>,
        _config: &ParseConfig,
    ) -> Result<Vec<SemanticBlock>> {
        // Basic grouping by line proximity
        let mut blocks = Vec::new();
        let mut current_group = Vec::new();
        let mut last_line = 0;

        for token in tokens {
            let token_line = token.line_number;
            if token_line > last_line + 1 && !current_group.is_empty() {
                // Gap detected, create a block
                let difficulty = self.assess_difficulty(&current_group);
                let block =
                    SemanticBlock::new(current_group, SemanticBlockType::Expression, difficulty);
                blocks.push(block);
                current_group = vec![token];
            } else {
                current_group.push(token);
            }
            last_line = token_line;
        }

        // Add final group
        if !current_group.is_empty() {
            let difficulty = self.assess_difficulty(&current_group);
            let block =
                SemanticBlock::new(current_group, SemanticBlockType::Expression, difficulty);
            blocks.push(block);
        }

        Ok(blocks)
    }
}

impl SyntaxHighlighter for CommonParser {
    fn highlight_token(&self, token: &Token) -> HighlightStyle {
        match token.token_type {
            TokenType::Keyword => HighlightStyle::fg(colors::BLUE),
            TokenType::Function => HighlightStyle::fg(colors::YELLOW),
            TokenType::Type => HighlightStyle::fg(colors::CYAN),
            TokenType::Literal => HighlightStyle::fg(colors::GREEN),
            TokenType::Comment => HighlightStyle::fg(colors::BRIGHT_BLACK),
            TokenType::Identifier => HighlightStyle::fg(colors::WHITE),
            TokenType::Operator => HighlightStyle::fg(colors::MAGENTA),
            _ => HighlightStyle::default(),
        }
    }
}

/// Classification of line types for parsing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineType {
    Empty,
    Comment,
    Import,
    Function,
    Type,
    Control,
    Declaration,
    Expression,
}

/// Check if line contains function-related keywords
fn contains_function_keywords(line: &str) -> bool {
    let function_keywords = ["function", "def", "fn", "func", "proc", "sub", "method"];
    function_keywords
        .iter()
        .any(|&keyword| line.contains(keyword))
}

/// Check if line contains type definition keywords
fn contains_type_keywords(line: &str) -> bool {
    let type_keywords = ["class", "struct", "interface", "type", "enum", "union"];
    type_keywords.iter().any(|&keyword| line.contains(keyword))
}

/// Check if line contains control flow keywords
fn contains_control_keywords(line: &str) -> bool {
    let control_keywords = [
        "if", "else", "for", "while", "switch", "case", "match", "when",
    ];
    control_keywords
        .iter()
        .any(|&keyword| line.contains(keyword))
}

/// Check if line contains declaration keywords
fn contains_declaration_keywords(line: &str) -> bool {
    let declaration_keywords = ["let", "var", "const", "static", "final", "dim"];
    declaration_keywords
        .iter()
        .any(|&keyword| line.contains(keyword))
}

/// Helper function to try other patterns when primary patterns don't match at start
fn try_other_common_patterns(
    remaining: &str,
    patterns: &CommonPatterns,
) -> (String, TokenType, usize) {
    // Try identifier pattern (common parser doesn't have a separate keyword pattern)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_common_parser_creation() {
        let parser = CommonParser::new(Language::Python);
        assert_eq!(parser.supported_language(), Language::Python);
    }

    #[test]
    fn test_line_classification() {
        let parser = CommonParser::new(Language::Python);

        assert_eq!(
            parser.classify_line("# This is a comment"),
            LineType::Comment
        );
        assert_eq!(parser.classify_line("import os"), LineType::Import);
        assert_eq!(parser.classify_line("def function():"), LineType::Function);
        assert_eq!(parser.classify_line("x = 5"), LineType::Declaration);
    }

    #[test]
    fn test_tokenize_simple_line() {
        let parser = CommonParser::new(Language::Python);
        let tokens = parser.tokenize_line("x = 42", 1).unwrap();

        assert!(tokens.len() >= 3); // x, =, 42
        assert_eq!(tokens[0].token_type, TokenType::Identifier);
        assert_eq!(tokens[1].token_type, TokenType::Operator);
        assert_eq!(tokens[2].token_type, TokenType::Literal);
    }
}
