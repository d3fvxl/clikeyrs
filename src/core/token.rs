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
    pub fn new(
        tokens: Vec<Token>,
        block_type: SemanticBlockType,
    ) -> Self {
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
            let chunk = SemanticBlock::new(
                current_tokens,
                SemanticBlockType::Expression,
            );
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
