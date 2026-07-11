//! AST Block types for separating AST parsing from formatting

use crate::core::Language;

/// A block extracted directly from AST parsing, before formatting
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstBlock {
    /// The type of AST block this represents
    pub block_type: AstBlockType,
    /// The programming language this block belongs to
    pub language: Language,
    /// Raw source text for this block
    pub source_text: String,
    /// Starting line number in the original source (1-based)
    pub start_line: usize,
    /// Ending line number in the original source (1-based)
    pub end_line: usize,
    /// Optional semantic description for learning
    pub description: Option<String>,
}

/// Types of AST blocks that can be extracted
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AstBlockType {
    /// Function signature only (for signature practice)
    FunctionSignature,
    /// Function body without signature
    FunctionBody,
    /// Complete function including signature + body
    CompleteFunction,
    /// Struct definition
    StructDefinition,
    /// Enum definition
    EnumDefinition,
    /// Impl block (implementation)
    ImplBlock,
    /// Individual method within impl block
    MethodDefinition,
    /// Type alias definition
    TypeAlias,
    /// Constant definition
    ConstantDefinition,
    /// Static definition
    StaticDefinition,
    /// Trait definition
    TraitDefinition,
    /// Module definition
    ModuleDefinition,
    /// Use/import statement
    ImportStatement,
    /// Macro definition
    MacroDefinition,
    /// Expression statement
    Expression,
    /// Comment block
    CommentBlock,
    /// Generic constraints and where clauses
    GenericConstraints,
    /// Struct fields only
    StructFields,
    /// Enum variants only
    EnumVariants,
    /// Match expression arms
    MatchArms,
    /// Top-level module items
    ModuleItems,
    /// For loop block
    ForLoop,
    /// While loop block
    WhileLoop,
    /// Infinite loop block
    InfiniteLoop,
    /// If conditional block
    IfStatement,
    /// If-let conditional block
    IfLetStatement,
    /// Match expression
    MatchExpression,
    /// Individual match arm
    MatchArm,
}

impl AstBlock {
    /// Create a new AST block
    pub fn new(
        block_type: AstBlockType,
        language: Language,
        source_text: String,
        start_line: usize,
        end_line: usize,
    ) -> Self {
        Self {
            block_type,
            language,
            source_text,
            start_line,
            end_line,
            description: None,
        }
    }

    /// Create a new AST block with description
    pub fn with_description(
        block_type: AstBlockType,
        language: Language,
        source_text: String,
        start_line: usize,
        end_line: usize,
        description: String,
    ) -> Self {
        Self {
            block_type,
            language,
            source_text,
            start_line,
            end_line,
            description: Some(description),
        }
    }

    /// Get the character count for this block
    pub fn char_count(&self) -> usize {
        self.source_text.len()
    }

    /// Get the line count for this block
    pub fn line_count(&self) -> usize {
        if self.end_line >= self.start_line {
            self.end_line - self.start_line + 1
        } else {
            1
        }
    }

    /// Check if this block is empty
    pub fn is_empty(&self) -> bool {
        self.source_text.trim().is_empty()
    }

    /// Get a trimmed version of the source text
    pub fn trimmed_source(&self) -> &str {
        self.source_text.trim()
    }
}

impl std::fmt::Display for AstBlockType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            AstBlockType::FunctionSignature => "Function Signature",
            AstBlockType::FunctionBody => "Function Body",
            AstBlockType::CompleteFunction => "Complete Function",
            AstBlockType::StructDefinition => "Struct Definition",
            AstBlockType::EnumDefinition => "Enum Definition",
            AstBlockType::ImplBlock => "Implementation Block",
            AstBlockType::MethodDefinition => "Method Definition",
            AstBlockType::TypeAlias => "Type Alias",
            AstBlockType::ConstantDefinition => "Constant Definition",
            AstBlockType::StaticDefinition => "Static Definition",
            AstBlockType::TraitDefinition => "Trait Definition",
            AstBlockType::ModuleDefinition => "Module Definition",
            AstBlockType::ImportStatement => "Import Statement",
            AstBlockType::MacroDefinition => "Macro Definition",
            AstBlockType::Expression => "Expression",
            AstBlockType::CommentBlock => "Comment Block",
            AstBlockType::GenericConstraints => "Generic Constraints",
            AstBlockType::StructFields => "Struct Fields",
            AstBlockType::EnumVariants => "Enum Variants",
            AstBlockType::MatchArms => "Match Arms",
            AstBlockType::ModuleItems => "Module Items",
            AstBlockType::ForLoop => "For Loop",
            AstBlockType::WhileLoop => "While Loop",
            AstBlockType::InfiniteLoop => "Infinite Loop",
            AstBlockType::IfStatement => "If Statement",
            AstBlockType::IfLetStatement => "If-Let Statement",
            AstBlockType::MatchExpression => "Match Expression",
            AstBlockType::MatchArm => "Match Arm",
        };
        write!(f, "{}", name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ast_block_creation() {
        let block = AstBlock::new(
            AstBlockType::FunctionSignature,
            Language::Rust,
            "fn test() -> i32".to_string(),
            1,
            1,
        );

        assert_eq!(block.block_type, AstBlockType::FunctionSignature);
        assert_eq!(block.language, Language::Rust);
        assert_eq!(block.source_text, "fn test() -> i32");
        assert_eq!(block.start_line, 1);
        assert_eq!(block.end_line, 1);
        assert_eq!(block.description, None);
        assert_eq!(block.char_count(), 16);
        assert_eq!(block.line_count(), 1);
        assert!(!block.is_empty());
    }

    #[test]
    fn test_ast_block_with_description() {
        let block = AstBlock::with_description(
            AstBlockType::CompleteFunction,
            Language::Rust,
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}".to_string(),
            1,
            3,
            "Simple addition function".to_string(),
        );

        assert_eq!(
            block.description,
            Some("Simple addition function".to_string())
        );
        assert_eq!(block.line_count(), 3);
    }

    #[test]
    fn test_empty_block() {
        let block = AstBlock::new(
            AstBlockType::Expression,
            Language::Rust,
            "   \n  \t  ".to_string(),
            1,
            1,
        );

        assert!(block.is_empty());
        assert_eq!(block.trimmed_source(), "");
    }

    #[test]
    fn test_block_type_display() {
        assert_eq!(
            AstBlockType::FunctionSignature.to_string(),
            "Function Signature"
        );
        assert_eq!(
            AstBlockType::CompleteFunction.to_string(),
            "Complete Function"
        );
        assert_eq!(AstBlockType::ImplBlock.to_string(), "Implementation Block");
    }
}
