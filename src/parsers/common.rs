//! Common parser implementation for languages without specific parsers

use crate::core::token::SemanticBlockType;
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
                let block = SemanticBlock::new(block_tokens.clone(), block_type);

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
                let block = SemanticBlock::new(current_group, SemanticBlockType::Expression);
                blocks.push(block);
                current_group = vec![token];
            } else {
                current_group.push(token);
            }
            last_line = token_line;
        }

        // Add final group
        if !current_group.is_empty() {
            let block = SemanticBlock::new(current_group, SemanticBlockType::Expression);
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

    #[test]
    fn test_line_classification_all_types() {
        let parser = CommonParser::new(Language::Python);

        assert_eq!(parser.classify_line(""), LineType::Empty);
        assert_eq!(parser.classify_line("   "), LineType::Empty);
        assert_eq!(
            parser.classify_line("// C-style comment"),
            LineType::Comment
        );
        assert_eq!(parser.classify_line("/* block comment"), LineType::Comment);
        assert_eq!(
            parser.classify_line("from os import path"),
            LineType::Import
        );
        assert_eq!(parser.classify_line("use std::io;"), LineType::Import);
        assert_eq!(parser.classify_line("using System;"), LineType::Import);
        assert_eq!(parser.classify_line("class Widget {"), LineType::Type);
        assert_eq!(parser.classify_line("struct Point {"), LineType::Type);
        assert_eq!(parser.classify_line("if ready {"), LineType::Control);
        assert_eq!(parser.classify_line("do_stuff()"), LineType::Expression);
        assert_eq!(
            parser.classify_line("const value = 10"),
            LineType::Declaration
        );
    }

    #[test]
    fn test_tokenize_line_token_types() {
        let parser = CommonParser::new(Language::Python);

        // Comment token consumes the rest of the line
        let tokens = parser.tokenize_line("# a comment", 1).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::Comment);

        // String literal is matched as a single literal token
        let tokens = parser.tokenize_line("name = \"hello world\"", 2).unwrap();
        let literal = tokens
            .iter()
            .find(|t| t.token_type == TokenType::Literal)
            .unwrap();
        assert_eq!(literal.content, "\"hello world\"");

        // Number with exponent notation
        let tokens = parser.tokenize_line("y = 1.5e3", 3).unwrap();
        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::Literal && t.content == "1.5e3"));

        // Unknown character falls back to a single operator token
        let tokens = parser.tokenize_line("@decorator", 4).unwrap();
        assert_eq!(tokens[0].content, "@");
        assert_eq!(tokens[0].token_type, TokenType::Operator);
        assert_eq!(tokens[1].token_type, TokenType::Identifier);
    }

    #[test]
    fn test_parse_source_python_snippet() {
        let parser = CommonParser::new(Language::Python);
        let source = r#"# Module docstring comment
import os
from sys import argv

def greet(name):
    message = "several words in a string"
    return message

x = 1
"#;

        let config = ParseConfig::new().with_min_block_size(1);
        let result = parser.parse_source(source, config).unwrap();

        assert_eq!(result.language, Language::Python);
        assert_eq!(result.stats.total_lines, 9);
        assert!(result.stats.blocks_created >= 3);
        assert!(!result.blocks.is_empty());
        assert!(!result.tokens.is_empty());

        // Comment and import blocks should be present with defaults
        assert!(result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::CommentBlock));
        assert!(result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::ImportGroup));
    }

    #[test]
    fn test_parse_source_multiline_string_literal() {
        let parser = CommonParser::new(Language::Python);
        let source = "text = \"\"\"first line\nsecond line\nthird line\"\"\"\nresult = len(text)\n";

        let config = ParseConfig::new().with_min_block_size(1);
        let result = parser.parse_source(source, config).unwrap();

        assert_eq!(result.stats.total_lines, 4);
        assert!(!result.blocks.is_empty());

        // The multiline string contents should survive tokenization
        let all_text: String = result
            .blocks
            .iter()
            .map(|b| b.text_content())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(all_text.contains("second"));
        assert!(all_text.contains("third"));
    }

    #[test]
    fn test_parse_source_excludes_comments_and_imports() {
        let parser = CommonParser::new(Language::Python);
        let source = "# only a comment\nimport os\nvalue = 42\n";

        let config = ParseConfig::new()
            .with_min_block_size(1)
            .with_comments(false)
            .with_imports(false);
        let result = parser.parse_source(source, config).unwrap();

        assert!(!result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::CommentBlock));
        assert!(!result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::ImportGroup));
        assert!(result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::DeclarationGroup));
    }

    #[test]
    fn test_parse_source_brace_delimited_blocks() {
        let parser = CommonParser::new(Language::JavaScript);
        let source = r#"function add(a, b) {
    return a + b;
}

class Counter {
    count = 0;
}

if (enabled) {
    run();
}
"#;

        let config = ParseConfig::new().with_min_block_size(1);
        let result = parser.parse_source(source, config).unwrap();

        assert!(result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::FunctionDefinition));
        assert!(result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::TypeDefinition));
        assert!(result
            .blocks
            .iter()
            .any(|b| b.block_type == SemanticBlockType::ControlFlow));
    }

    #[test]
    fn test_parse_source_incomplete_function_falls_back_to_expression() {
        let parser = CommonParser::new(Language::Python);
        // Function-like line without any brace-delimited body
        let source = "def compute(a, b):\n";

        let config = ParseConfig::new().with_min_block_size(1);
        let result = parser.parse_source(source, config).unwrap();

        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.blocks[0].block_type, SemanticBlockType::Expression);
    }

    #[test]
    fn test_parse_source_splits_oversized_blocks() {
        let parser = CommonParser::new(Language::Python);
        let source = "very_long_variable_name = another_long_name + yet_another_long_identifier\n";

        let config = ParseConfig::new()
            .with_min_block_size(1)
            .with_max_block_size(20);
        let result = parser.parse_source(source, config).unwrap();

        assert!(result.stats.blocks_split >= 1);
        assert!(result.blocks.len() > 1);
    }

    #[test]
    fn test_find_matching_delimiter() {
        let parser = CommonParser::new(Language::JavaScript);
        let lines = vec!["function f() {", "  inner();", "}"];

        assert_eq!(parser.find_matching_delimiter(&lines, 0, '{', '}'), Some(2));

        let unclosed = vec!["function f() {", "  inner();"];
        assert_eq!(parser.find_matching_delimiter(&unclosed, 0, '{', '}'), None);
    }

    #[test]
    fn test_group_into_blocks_by_line_gaps() {
        let parser = CommonParser::new(Language::Python);
        let make_token = |content: &str, line: usize| {
            Token::new(
                content.to_string(),
                TokenType::Identifier,
                line,
                0,
                Language::Python,
            )
        };

        let tokens = vec![
            make_token("alpha", 1),
            make_token("beta", 2),
            // Gap between line 2 and line 5 should start a new block
            make_token("gamma", 5),
        ];

        let blocks = parser
            .group_into_blocks(tokens, &ParseConfig::new())
            .unwrap();

        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].tokens.len(), 2);
        assert_eq!(blocks[1].tokens.len(), 1);
        assert_eq!(blocks[1].tokens[0].content, "gamma");
    }

    #[test]
    fn test_syntax_highlighting_styles() {
        let parser = CommonParser::new(Language::Python);
        let make_token =
            |token_type: TokenType| Token::new("x".to_string(), token_type, 1, 0, Language::Python);

        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Keyword)),
            HighlightStyle::fg(colors::BLUE)
        );
        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Function)),
            HighlightStyle::fg(colors::YELLOW)
        );
        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Type)),
            HighlightStyle::fg(colors::CYAN)
        );
        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Literal)),
            HighlightStyle::fg(colors::GREEN)
        );
        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Comment)),
            HighlightStyle::fg(colors::BRIGHT_BLACK)
        );
        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Identifier)),
            HighlightStyle::fg(colors::WHITE)
        );
        assert_eq!(
            parser.highlight_token(&make_token(TokenType::Operator)),
            HighlightStyle::fg(colors::MAGENTA)
        );
    }
}
