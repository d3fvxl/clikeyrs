//! Token and semantic block definitions for code parsing

use crate::core::Language;
use std::fmt;

/// Types of tokens that can be extracted from code
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    /// Function definitions and calls
    Function,
    /// Type definitions (struct, enum, class, etc.)
    Type,
    /// Variable declarations and assignments
    Declaration,
    /// Control flow statements (if, for, while, etc.)
    Control,
    /// Import/use statements
    Import,
    /// Attributes, annotations, decorators
    Attribute,
    /// Comments (single-line and multi-line)
    Comment,
    /// String and numeric literals
    Literal,
    /// Keywords specific to the language
    Keyword,
    /// Operators (+, -, ==, etc.)
    Operator,
    /// Identifiers (variable names, function names)
    Identifier,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            TokenType::Function => "Function",
            TokenType::Type => "Type",
            TokenType::Declaration => "Declaration",
            TokenType::Control => "Control",
            TokenType::Import => "Import",
            TokenType::Attribute => "Attribute",
            TokenType::Comment => "Comment",
            TokenType::Literal => "Literal",
            TokenType::Keyword => "Keyword",
            TokenType::Operator => "Operator",
            TokenType::Identifier => "Identifier",
        };
        write!(f, "{}", name)
    }
}

/// A single token extracted from code
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The actual text content of the token
    pub content: String,
    /// The type/category of this token
    pub token_type: TokenType,
    /// Line number where this token appears (1-based)
    pub line_number: usize,
    /// Column position where this token starts (0-based)
    pub column: usize,
    /// Programming language this token belongs to
    pub language: Language,
    /// Optional semantic description for learning
    pub description: Option<String>,
}

impl Token {
    /// Create a new token
    pub fn new(
        content: String,
        token_type: TokenType,
        line_number: usize,
        column: usize,
        language: Language,
    ) -> Self {
        Self {
            content,
            token_type,
            line_number,
            column,
            language,
            description: None,
        }
    }

    /// Create a new token with description
    pub fn with_description(
        content: String,
        token_type: TokenType,
        line_number: usize,
        column: usize,
        language: Language,
        description: String,
    ) -> Self {
        Self {
            content,
            token_type,
            line_number,
            column,
            language,
            description: Some(description),
        }
    }

    /// Get the length of the token content
    pub fn len(&self) -> usize {
        self.content.len()
    }

    /// Check if the token is empty
    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    /// Get display text for the token (content + optional type info)
    pub fn display_text(&self) -> String {
        if let Some(desc) = &self.description {
            format!("{} /* {} */", self.content, desc)
        } else {
            self.content.clone()
        }
    }
}

/// A semantic block represents a logical grouping of tokens
/// that form a complete programming construct
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticBlock {
    /// The tokens that make up this block
    pub tokens: Vec<Token>,
    /// Type of semantic block
    pub block_type: SemanticBlockType,
    /// Starting line number (1-based)
    pub start_line: usize,
    /// Ending line number (1-based)
    pub end_line: usize,
    /// Optional description explaining what this block does
    pub description: Option<String>,
}

/// Types of semantic blocks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticBlockType {
    /// Function definition with body
    FunctionDefinition,
    /// Struct/class definition
    TypeDefinition,
    /// Import/use statements group
    ImportGroup,
    /// Variable declarations group
    DeclarationGroup,
    /// Control flow block (if, for, while with body)
    ControlFlow,
    /// Comment block
    CommentBlock,
    /// Single expression or statement
    Expression,
    /// Module or namespace definition
    Module,

    // New AST-derived types
    /// Just function signature for practice
    FunctionSignature,
    /// Function body without signature
    FunctionBody,
    /// Complete function including signature + body
    CompleteFunction,
    /// Complete impl block
    ImplBlock,
    /// Individual method within impl
    MethodDefinition,
    /// Just struct field definitions
    StructFields,
    /// Enum variant definitions
    EnumVariants,
    /// Match expression arms
    MatchArms,
    /// Where clauses and generic bounds
    GenericConstraints,
    /// Top-level module items
    ModuleItems,
}

impl SemanticBlock {
    /// Create a new semantic block
    pub fn new(tokens: Vec<Token>, block_type: SemanticBlockType) -> Self {
        let start_line = tokens.first().map(|t| t.line_number).unwrap_or(0);
        let end_line = tokens.last().map(|t| t.line_number).unwrap_or(0);

        Self {
            tokens,
            block_type,
            start_line,
            end_line,
            description: None,
        }
    }

    /// Create a semantic block with description
    pub fn with_description(
        tokens: Vec<Token>,
        block_type: SemanticBlockType,
        description: String,
    ) -> Self {
        let mut block = Self::new(tokens, block_type);
        block.description = Some(description);
        block
    }

    /// Create a semantic block with original text content
    pub fn with_original_text(
        tokens: Vec<Token>,
        block_type: SemanticBlockType,
        original_text: String,
    ) -> Self {
        let start_line = tokens.first().map(|t| t.line_number).unwrap_or(1);
        let end_line = tokens.last().map(|t| t.line_number).unwrap_or(1);

        let mut block = Self {
            tokens,
            block_type,
            start_line,
            end_line,
            description: None,
        };

        // If tokens are empty but we have original text, create a single token
        if block.tokens.is_empty() && !original_text.is_empty() {
            block.tokens = vec![Token::new(
                original_text,
                TokenType::Identifier,
                start_line,
                0,
                Language::Rust, // Default language, should be updated by caller if needed
            )];
        }

        block
    }

    /// Get the total character count for this block
    pub fn char_count(&self) -> usize {
        self.tokens.iter().map(|t| t.len()).sum()
    }

    /// Get the complete text content of this block
    pub fn text_content(&self) -> String {
        self.tokens
            .iter()
            .map(|t| t.content.as_str())
            .collect::<Vec<_>>()
            .join("")
    }

    /// Get display text with formatting and descriptions
    pub fn display_content(&self) -> String {
        self.tokens
            .iter()
            .map(|t| t.display_text())
            .collect::<Vec<_>>()
            .join("")
    }

    /// Split this block into smaller chunks if it's too long
    pub fn split_into_chunks(&self, max_size: usize) -> Vec<SemanticBlock> {
        if self.char_count() <= max_size {
            return vec![self.clone()];
        }

        let mut chunks = Vec::new();
        let mut current_tokens = Vec::new();
        let mut current_size = 0;

        for token in &self.tokens {
            let token_size = token.len();

            if current_size + token_size > max_size && !current_tokens.is_empty() {
                // Create chunk from current tokens
                let chunk = SemanticBlock::new(
                    current_tokens,
                    SemanticBlockType::Expression, // Chunks are treated as expressions
                );
                chunks.push(chunk);

                // Start new chunk
                current_tokens = vec![token.clone()];
                current_size = token_size;
            } else {
                current_tokens.push(token.clone());
                current_size += token_size;
            }
        }

        // Add remaining tokens as final chunk
        if !current_tokens.is_empty() {
            let chunk = SemanticBlock::new(current_tokens, SemanticBlockType::Expression);
            chunks.push(chunk);
        }

        chunks
    }
}

impl fmt::Display for SemanticBlockType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            SemanticBlockType::FunctionDefinition => "Function Definition",
            SemanticBlockType::TypeDefinition => "Type Definition",
            SemanticBlockType::ImportGroup => "Import Group",
            SemanticBlockType::DeclarationGroup => "Declaration Group",
            SemanticBlockType::ControlFlow => "Control Flow",
            SemanticBlockType::CommentBlock => "Comment Block",
            SemanticBlockType::Expression => "Expression",
            SemanticBlockType::Module => "Module",
            SemanticBlockType::FunctionSignature => "Function Signature",
            SemanticBlockType::FunctionBody => "Function Body",
            SemanticBlockType::CompleteFunction => "Complete Function",
            SemanticBlockType::ImplBlock => "Implementation Block",
            SemanticBlockType::MethodDefinition => "Method Definition",
            SemanticBlockType::StructFields => "Struct Fields",
            SemanticBlockType::EnumVariants => "Enum Variants",
            SemanticBlockType::MatchArms => "Match Arms",
            SemanticBlockType::GenericConstraints => "Generic Constraints",
            SemanticBlockType::ModuleItems => "Module Items",
        };
        write!(f, "{}", name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_token(content: &str, line: usize, column: usize) -> Token {
        Token::new(
            content.to_string(),
            TokenType::Identifier,
            line,
            column,
            Language::Rust,
        )
    }

    #[test]
    fn test_token_type_display() {
        let cases = [
            (TokenType::Function, "Function"),
            (TokenType::Type, "Type"),
            (TokenType::Declaration, "Declaration"),
            (TokenType::Control, "Control"),
            (TokenType::Import, "Import"),
            (TokenType::Attribute, "Attribute"),
            (TokenType::Comment, "Comment"),
            (TokenType::Literal, "Literal"),
            (TokenType::Keyword, "Keyword"),
            (TokenType::Operator, "Operator"),
            (TokenType::Identifier, "Identifier"),
        ];

        for (token_type, expected) in cases {
            assert_eq!(token_type.to_string(), expected);
        }
    }

    #[test]
    fn test_token_new() {
        let token = Token::new(
            "fn main".to_string(),
            TokenType::Function,
            3,
            4,
            Language::Rust,
        );

        assert_eq!(token.content, "fn main");
        assert_eq!(token.token_type, TokenType::Function);
        assert_eq!(token.line_number, 3);
        assert_eq!(token.column, 4);
        assert_eq!(token.language, Language::Rust);
        assert_eq!(token.description, None);
    }

    #[test]
    fn test_token_with_description() {
        let token = Token::with_description(
            "let x = 1;".to_string(),
            TokenType::Declaration,
            1,
            0,
            Language::Rust,
            "variable binding".to_string(),
        );

        assert_eq!(token.description, Some("variable binding".to_string()));
        assert_eq!(token.display_text(), "let x = 1; /* variable binding */");
    }

    #[test]
    fn test_token_len_and_is_empty() {
        let token = make_token("hello", 1, 0);
        assert_eq!(token.len(), 5);
        assert!(!token.is_empty());

        let empty = make_token("", 1, 0);
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());
    }

    #[test]
    fn test_token_display_text_without_description() {
        let token = make_token("value", 1, 0);
        assert_eq!(token.display_text(), "value");
    }

    #[test]
    fn test_semantic_block_new() {
        let tokens = vec![make_token("fn foo()", 2, 0), make_token(" {}", 4, 8)];
        let block = SemanticBlock::new(tokens, SemanticBlockType::FunctionDefinition);

        assert_eq!(block.block_type, SemanticBlockType::FunctionDefinition);
        assert_eq!(block.start_line, 2);
        assert_eq!(block.end_line, 4);
        assert_eq!(block.description, None);
    }

    #[test]
    fn test_semantic_block_new_empty_tokens() {
        let block = SemanticBlock::new(Vec::new(), SemanticBlockType::Expression);
        assert_eq!(block.start_line, 0);
        assert_eq!(block.end_line, 0);
        assert_eq!(block.char_count(), 0);
        assert_eq!(block.text_content(), "");
    }

    #[test]
    fn test_semantic_block_with_description() {
        let tokens = vec![make_token("struct Foo;", 1, 0)];
        let block = SemanticBlock::with_description(
            tokens,
            SemanticBlockType::TypeDefinition,
            "unit struct".to_string(),
        );

        assert_eq!(block.description, Some("unit struct".to_string()));
        assert_eq!(block.block_type, SemanticBlockType::TypeDefinition);
    }

    #[test]
    fn test_semantic_block_with_original_text_creates_token_when_empty() {
        let block = SemanticBlock::with_original_text(
            Vec::new(),
            SemanticBlockType::Expression,
            "let x = 1;".to_string(),
        );

        assert_eq!(block.tokens.len(), 1);
        assert_eq!(block.tokens[0].content, "let x = 1;");
        assert_eq!(block.tokens[0].token_type, TokenType::Identifier);
        assert_eq!(block.start_line, 1);
        assert_eq!(block.end_line, 1);
    }

    #[test]
    fn test_semantic_block_with_original_text_keeps_existing_tokens() {
        let tokens = vec![make_token("existing", 5, 0)];
        let block = SemanticBlock::with_original_text(
            tokens,
            SemanticBlockType::Expression,
            "ignored".to_string(),
        );

        assert_eq!(block.tokens.len(), 1);
        assert_eq!(block.tokens[0].content, "existing");
        assert_eq!(block.start_line, 5);
        assert_eq!(block.end_line, 5);
    }

    #[test]
    fn test_semantic_block_with_original_text_empty_everything() {
        let block = SemanticBlock::with_original_text(
            Vec::new(),
            SemanticBlockType::Expression,
            String::new(),
        );

        assert!(block.tokens.is_empty());
        assert_eq!(block.start_line, 1);
        assert_eq!(block.end_line, 1);
    }

    #[test]
    fn test_semantic_block_char_count_and_text_content() {
        let tokens = vec![make_token("let ", 1, 0), make_token("x", 1, 4)];
        let block = SemanticBlock::new(tokens, SemanticBlockType::DeclarationGroup);

        assert_eq!(block.char_count(), 5);
        assert_eq!(block.text_content(), "let x");
    }

    #[test]
    fn test_semantic_block_display_content_with_descriptions() {
        let tokens = vec![
            make_token("x", 1, 0),
            Token::with_description(
                "y".to_string(),
                TokenType::Identifier,
                1,
                1,
                Language::Rust,
                "second".to_string(),
            ),
        ];
        let block = SemanticBlock::new(tokens, SemanticBlockType::Expression);

        assert_eq!(block.display_content(), "xy /* second */");
    }

    #[test]
    fn test_split_into_chunks_no_split_needed() {
        let tokens = vec![make_token("short", 1, 0)];
        let block = SemanticBlock::new(tokens, SemanticBlockType::Expression);

        let chunks = block.split_into_chunks(100);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0], block);
    }

    #[test]
    fn test_split_into_chunks_splits_large_block() {
        let tokens = vec![
            make_token("aaaa", 1, 0),
            make_token("bbbb", 1, 4),
            make_token("cccc", 1, 8),
        ];
        let block = SemanticBlock::new(tokens, SemanticBlockType::FunctionDefinition);

        let chunks = block.split_into_chunks(8);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].text_content(), "aaaabbbb");
        assert_eq!(chunks[1].text_content(), "cccc");
        for chunk in &chunks {
            assert_eq!(chunk.block_type, SemanticBlockType::Expression);
        }
    }

    #[test]
    fn test_split_into_chunks_oversized_single_token() {
        let tokens = vec![make_token("0123456789", 1, 0), make_token("ab", 1, 10)];
        let block = SemanticBlock::new(tokens, SemanticBlockType::Expression);

        let chunks = block.split_into_chunks(4);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].text_content(), "0123456789");
        assert_eq!(chunks[1].text_content(), "ab");
    }

    #[test]
    fn test_semantic_block_type_display() {
        let cases = [
            (SemanticBlockType::FunctionDefinition, "Function Definition"),
            (SemanticBlockType::TypeDefinition, "Type Definition"),
            (SemanticBlockType::ImportGroup, "Import Group"),
            (SemanticBlockType::DeclarationGroup, "Declaration Group"),
            (SemanticBlockType::ControlFlow, "Control Flow"),
            (SemanticBlockType::CommentBlock, "Comment Block"),
            (SemanticBlockType::Expression, "Expression"),
            (SemanticBlockType::Module, "Module"),
            (SemanticBlockType::FunctionSignature, "Function Signature"),
            (SemanticBlockType::FunctionBody, "Function Body"),
            (SemanticBlockType::CompleteFunction, "Complete Function"),
            (SemanticBlockType::ImplBlock, "Implementation Block"),
            (SemanticBlockType::MethodDefinition, "Method Definition"),
            (SemanticBlockType::StructFields, "Struct Fields"),
            (SemanticBlockType::EnumVariants, "Enum Variants"),
            (SemanticBlockType::MatchArms, "Match Arms"),
            (SemanticBlockType::GenericConstraints, "Generic Constraints"),
            (SemanticBlockType::ModuleItems, "Module Items"),
        ];

        for (block_type, expected) in cases {
            assert_eq!(block_type.to_string(), expected);
        }
    }
}
