//! AST-based Rust parser that extracts raw AST blocks without formatting

use crate::core::{ast_block::{AstBlock, AstBlockType}, Language, SemanticBlock, SemanticBlockType, Token, TokenType};
use crate::parsers::{ast_parser::{AstParser, AstParseConfig}, traits::{LanguageParser, ParseConfig, ParseResult, ParseStats, SyntaxHighlighter, HighlightStyle}};
use crate::Result;
use syn::{Item, ItemFn, ItemStruct, ItemEnum, ItemImpl, ImplItem, ItemUse};
use syn::visit::Visit;
use syn::spanned::Spanned;
use quote::quote;


/// AST-based Rust parser that extracts raw AST blocks without formatting
pub struct AstRustParser {
    // No state needed - parser is stateless
}

impl Default for AstRustParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AstRustParser {
    /// Create a new Rust AST parser
    pub fn new() -> Self {
        Self {}
    }

    /// Extract raw AST blocks from source code
    fn extract_ast_blocks_raw(&self, source: &str, config: &AstParseConfig) -> Result<Vec<AstBlock>> {
        // Parse the source into AST
        let syntax_tree = syn::parse_file(source)?;

        // Use visitor to extract raw AST blocks
        let mut extractor = RawAstExtractor::new(source, config.clone());
        extractor.visit_file(&syntax_tree);

        Ok(extractor.blocks)
    }

    /// Convert AstBlocks to SemanticBlocks (for backward compatibility)
    fn ast_blocks_to_semantic_blocks(&self, ast_blocks: Vec<AstBlock>) -> Vec<SemanticBlock> {
        ast_blocks
            .into_iter()
            .map(|ast_block| {
                // Create a single token from the AST block source text
                let token = Token::new(
                    ast_block.source_text,
                    TokenType::Identifier,
                    ast_block.start_line,
                    0,
                    ast_block.language,
                );

                // Map AstBlockType to SemanticBlockType
                let semantic_type = match ast_block.block_type {
                    AstBlockType::FunctionSignature => SemanticBlockType::FunctionSignature,
                    AstBlockType::FunctionBody => SemanticBlockType::FunctionBody,
                    AstBlockType::CompleteFunction => SemanticBlockType::CompleteFunction,
                    AstBlockType::StructDefinition => SemanticBlockType::TypeDefinition,
                    AstBlockType::EnumDefinition => SemanticBlockType::TypeDefinition,
                    AstBlockType::ImplBlock => SemanticBlockType::ImplBlock,
                    AstBlockType::MethodDefinition => SemanticBlockType::MethodDefinition,
                    AstBlockType::ImportStatement => SemanticBlockType::ImportGroup,
                    AstBlockType::CommentBlock => SemanticBlockType::CommentBlock,
                    AstBlockType::Expression => SemanticBlockType::Expression,
                    AstBlockType::GenericConstraints => SemanticBlockType::GenericConstraints,
                    AstBlockType::StructFields => SemanticBlockType::StructFields,
                    AstBlockType::EnumVariants => SemanticBlockType::EnumVariants,
                    AstBlockType::MatchArms => SemanticBlockType::MatchArms,
                    AstBlockType::ModuleItems => SemanticBlockType::ModuleItems,
                    _ => SemanticBlockType::Expression,
                };

                let mut semantic_block = SemanticBlock::new(vec![token], semantic_type);
                semantic_block.start_line = ast_block.start_line;
                semantic_block.end_line = ast_block.end_line;
                semantic_block.description = ast_block.description;
                semantic_block
            })
            .collect()
    }
}

/// Raw AST extractor that produces AstBlocks without formatting
struct RawAstExtractor {
    source_lines: Vec<String>,
    config: AstParseConfig,
    blocks: Vec<AstBlock>,
}

impl RawAstExtractor {
    fn new(source: &str, config: AstParseConfig) -> Self {
        Self {
            source_lines: source.lines().map(|s| s.to_string()).collect(),
            config,
            blocks: Vec::new(),
        }
    }



    /// Extract source text for a specific AST item using its span
    fn extract_item_source(&self, item: &Item) -> String {
        // Use quote to convert the AST back to source text
        // This gives us the exact formatted representation of the item
        quote::quote!(#item).to_string()
    }

    /// Get line range for an AST item using span information
    fn get_item_line_range(&self, item: &Item) -> (usize, usize) {
        // Get the span of the item
        let _span = match item {
            Item::Fn(f) => f.span(),
            Item::Struct(s) => s.span(),
            Item::Enum(e) => e.span(),
            Item::Impl(i) => i.span(),
            Item::Use(u) => u.span(),
            Item::Trait(t) => t.span(),
            Item::Type(t) => t.span(),
            Item::Const(c) => c.span(),
            Item::Static(s) => s.span(),
            Item::Macro(m) => m.span(),
            Item::Mod(m) => m.span(),
            _ => return (1, 1),
        };

        // Find the line numbers by searching for the item's text representation in source
        let item_text = quote::quote!(#item).to_string();
        let item_lines: Vec<&str> = item_text.lines().collect();

        if item_lines.is_empty() {
            return (1, 1);
        }

        // Try to find the first line of the item in the source
        let first_line = item_lines[0].trim();

        for (line_idx, source_line) in self.source_lines.iter().enumerate() {
            if source_line.trim().starts_with(first_line) || first_line.starts_with(source_line.trim()) {
                let start_line = line_idx + 1;
                let end_line = start_line + item_lines.len() - 1;
                return (start_line, end_line.min(self.source_lines.len()));
            }
        }

        // Fallback: estimate based on item type
        match item {
            Item::Use(_) => (1, 1),
            Item::Const(_) | Item::Static(_) => (1, 2),
            Item::Type(_) => (1, 2),
            Item::Struct(_) => (1, 8),
            Item::Enum(_) => (1, 10),
            Item::Trait(_) => (1, 10),
            Item::Fn(_) => (1, 15),
            Item::Impl(_) => (1, 20),
            _ => (1, 5),
        }
    }



    /// Create an AST block directly from an AST item
    fn create_ast_block_from_item(
        &self,
        item: &Item,
        block_type: AstBlockType,
        description: Option<String>,
    ) -> AstBlock {
        let source_text = self.extract_item_source(item);
        let (start_line, end_line) = self.get_item_line_range(item);

        match description {
            Some(desc) => AstBlock::with_description(
                block_type,
                Language::Rust,
                source_text,
                start_line,
                end_line,
                desc,
            ),
            None => AstBlock::new(
                block_type,
                Language::Rust,
                source_text,
                start_line,
                end_line,
            ),
        }
    }


}

impl<'ast> Visit<'ast> for RawAstExtractor {
    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        // Extract complete function as one block
        let complete_function = self.create_ast_block_from_item(
            &Item::Fn(item.clone()),
            AstBlockType::CompleteFunction,
            Some(format!("Function: {}", item.sig.ident)),
        );
        self.blocks.push(complete_function);

        // Also extract function signature separately for signature practice
        let item_sig = &item.sig;
        let sig_text = format!("{} {{}}", quote!(#item_sig).to_string());
        let (start_line, _) = self.get_item_line_range(&Item::Fn(item.clone()));
        let sig_block = AstBlock::with_description(
            AstBlockType::FunctionSignature,
            Language::Rust,
            sig_text,
            start_line,
            start_line,
            format!("Function signature: {}", item.sig.ident),
        );
        self.blocks.push(sig_block);

        // Continue visiting nested items
        syn::visit::visit_item_fn(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        let struct_block = self.create_ast_block_from_item(
            &Item::Struct(item.clone()),
            AstBlockType::StructDefinition,
            Some(format!("Struct: {}", item.ident)),
        );
        self.blocks.push(struct_block);

        syn::visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast ItemEnum) {
        let enum_block = self.create_ast_block_from_item(
            &Item::Enum(item.clone()),
            AstBlockType::EnumDefinition,
            Some(format!("Enum: {}", item.ident)),
        );
        self.blocks.push(enum_block);

        syn::visit::visit_item_enum(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast ItemImpl) {
        if self.config.separate_methods {
            // Extract individual methods from impl block
            for impl_item in &item.items {
                if let ImplItem::Fn(method) = impl_item {
                    let method_text = quote!(#method).to_string();
                    let (start_line, end_line) = self.get_item_line_range(&Item::Impl(item.clone()));

                    let method_block = AstBlock::with_description(
                        AstBlockType::MethodDefinition,
                        Language::Rust,
                        method_text,
                        start_line,
                        end_line,
                        format!("Method: {}", method.sig.ident),
                    );
                    self.blocks.push(method_block);
                }
            }
        } else {
            // Extract complete impl block
            let impl_block = self.create_ast_block_from_item(
                &Item::Impl(item.clone()),
                AstBlockType::ImplBlock,
                Some("Implementation block".to_string()),
            );
            self.blocks.push(impl_block);
        }

        syn::visit::visit_item_impl(self, item);
    }

    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        if !self.config.include_imports {
            return;
        }

        let use_block = self.create_ast_block_from_item(
            &Item::Use(item.clone()),
            AstBlockType::ImportStatement,
            Some("Import statement".to_string()),
        );
        self.blocks.push(use_block);

        syn::visit::visit_item_use(self, item);
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let trait_block = self.create_ast_block_from_item(
            &Item::Trait(item.clone()),
            AstBlockType::TraitDefinition,
            Some(format!("Trait: {}", item.ident)),
        );
        self.blocks.push(trait_block);

        syn::visit::visit_item_trait(self, item);
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        let type_block = self.create_ast_block_from_item(
            &Item::Type(item.clone()),
            AstBlockType::TypeAlias,
            Some(format!("Type alias: {}", item.ident)),
        );
        self.blocks.push(type_block);

        syn::visit::visit_item_type(self, item);
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        let const_block = self.create_ast_block_from_item(
            &Item::Const(item.clone()),
            AstBlockType::ConstantDefinition,
            Some(format!("Constant: {}", item.ident)),
        );
        self.blocks.push(const_block);

        syn::visit::visit_item_const(self, item);
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        let static_block = self.create_ast_block_from_item(
            &Item::Static(item.clone()),
            AstBlockType::StaticDefinition,
            Some(format!("Static: {}", item.ident)),
        );
        self.blocks.push(static_block);

        syn::visit::visit_item_static(self, item);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if let Some(ident) = &item.ident {
            let macro_block = self.create_ast_block_from_item(
                &Item::Macro(item.clone()),
                AstBlockType::MacroDefinition,
                Some(format!("Macro: {}", ident)),
            );
            self.blocks.push(macro_block);
        }

        syn::visit::visit_item_macro(self, item);
    }
}

// Implement AstParser trait for the new interface
impl AstParser for AstRustParser {
    fn supported_language(&self) -> Language {
        Language::Rust
    }

    fn parse_source(&self, source: &str) -> Result<Vec<AstBlock>> {
        let config = AstParseConfig::default();
        self.extract_ast_blocks_raw(source, &config)
    }
}

// Keep backward compatibility with LanguageParser trait
impl LanguageParser for AstRustParser {
    fn supported_language(&self) -> Language {
        Language::Rust
    }

    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult> {
        let mut stats = ParseStats::new();

        // Convert ParseConfig to AstParseConfig
        let ast_config = AstParseConfig {
            include_comments: config.include_comments,
            include_imports: config.include_imports,
            separate_signatures: true,
            separate_methods: true,
            max_block_size: Some(config.max_block_size),
            extract_descriptions: config.extract_descriptions,
        };

        // Extract raw AST blocks
        let ast_blocks = self.extract_ast_blocks_raw(source, &ast_config)?;

        // Convert to SemanticBlocks for backward compatibility
        let blocks = self.ast_blocks_to_semantic_blocks(ast_blocks.clone());

        // Create tokens from blocks
        let mut all_tokens = Vec::new();
        for block in &blocks {
            all_tokens.extend(block.tokens.clone());
        }

        // Update statistics
        stats.total_lines = source.lines().count();
        stats.blocks_created = blocks.len();
        stats.tokens_extracted = all_tokens.len();

        Ok(ParseResult {
            blocks,
            tokens: all_tokens,
            language: Language::Rust,
            stats,
        })
    }

    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<Token>> {
        let token = Token::new(
            line.to_string(),
            TokenType::Identifier,
            line_number,
            0,
            Language::Rust,
        );

        Ok(vec![token])
    }

    fn group_into_blocks(&self, tokens: Vec<Token>, _config: &ParseConfig) -> Result<Vec<SemanticBlock>> {
        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        let block = SemanticBlock::new(tokens, SemanticBlockType::Expression);
        Ok(vec![block])
    }
}

impl SyntaxHighlighter for AstRustParser {
    fn highlight_token(&self, token: &Token) -> HighlightStyle {
        match token.token_type {
            TokenType::Keyword => HighlightStyle::default(),
            TokenType::Function => HighlightStyle::default(),
            TokenType::Type => HighlightStyle::default(),
            TokenType::Comment => HighlightStyle::default(),
            TokenType::Literal => HighlightStyle::default(),
            _ => HighlightStyle::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = AstRustParser::new();
        assert_eq!(AstParser::supported_language(&parser), Language::Rust);
    }

    #[test]
    fn test_function_extraction_with_separate_signatures() {
        let parser = AstRustParser::new();
        let source = r#"fn add(a: i32, b: i32) -> i32 {
    a + b
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should extract complete function and signature separately when separate_signatures is true
        assert_eq!(result.len(), 2);

        let has_complete = result.iter()
            .any(|b| matches!(b.block_type, AstBlockType::CompleteFunction));
        let has_signature = result.iter()
            .any(|b| matches!(b.block_type, AstBlockType::FunctionSignature));

        assert!(has_complete, "Should extract complete function");
        assert!(has_signature, "Should extract function signature");
    }

    #[test]
    fn test_struct_extraction() {
        let parser = AstRustParser::new();
        let source = r#"pub struct User {
    name: String,
    age: u32,
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let has_struct = result.iter()
            .any(|b| matches!(b.block_type, AstBlockType::StructDefinition));

        assert!(has_struct, "Should extract struct definition");
        assert!(!result.is_empty(), "Should extract at least one block");
    }

    #[test]
    fn test_enum_extraction() {
        let parser = AstRustParser::new();
        let source = r#"enum Color {
    Red,
    Blue,
    Custom(u8, u8, u8),
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let has_enum = result.iter()
            .any(|b| matches!(b.block_type, AstBlockType::EnumDefinition));

        assert!(has_enum, "Should extract enum definition");
    }

    #[test]
    fn test_impl_block_extraction() {
        let parser = AstRustParser::new();
        let source = r#"impl User {
    pub fn new(name: String) -> Self {
        Self { name, age: 0 }
    }

    fn get_age(&self) -> u32 {
        self.age
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let method_count = result.iter()
            .filter(|b| matches!(b.block_type, AstBlockType::MethodDefinition))
            .count();

        assert!(method_count > 0, "Should extract method definitions");
    }

    #[test]
    fn test_multiple_items_extraction() {
        let parser = AstRustParser::new();
        let source = r#"struct Point { x: i32, y: i32 }

impl Point {
    fn new() -> Self { Point { x: 0, y: 0 } }
}

fn main() {
    let p = Point::new();
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should extract multiple different types
        let block_types: Vec<_> = result.iter()
            .map(|b| b.block_type)
            .collect();

        let has_struct = block_types.contains(&AstBlockType::StructDefinition);
        let has_method = block_types.contains(&AstBlockType::MethodDefinition);
        let has_function = block_types.contains(&AstBlockType::FunctionSignature) ||
                          block_types.contains(&AstBlockType::FunctionBody);

        assert!(has_struct, "Should have struct");
        assert!(has_method, "Should have method");
        assert!(has_function, "Should have function");
    }

    #[test]
    fn test_blocks_have_content() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() -> bool {
    true
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        for block in &result {
            assert!(!block.source_text.trim().is_empty(),
                   "All blocks should have non-empty content");
            assert!(block.source_text.len() > 1,
                   "Blocks should contain substantial text");
        }
    }

    #[test]
    fn test_block_descriptions_exist() {
        let parser = AstRustParser::new();
        let source = r#"fn calculate(x: i32) -> i32 {
    x * 2
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        for block in &result {
            assert!(block.description.is_some(),
                   "All blocks should have descriptions");

            if let Some(desc) = &block.description {
                assert!(!desc.trim().is_empty(),
                       "Descriptions should not be empty");
            }
        }
    }

    #[test]
    fn test_function_signature_content() {
        let parser = AstRustParser::new();
        let source = r#"pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let signature = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionSignature))
            .expect("Should have function signature");

        // Should contain key signature elements (with quote formatting)
        assert!(signature.source_text.contains("greet"));
        assert!(signature.source_text.contains("str"));
        assert!(signature.source_text.contains("String"));
    }

    #[test]
    fn test_complete_function_content() {
        let parser = AstRustParser::new();
        let source = r#"fn double(x: i32) -> i32 {
    x * 2
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let complete = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::CompleteFunction))
            .expect("Should have complete function");

        // Should contain the function implementation
        assert!(complete.source_text.contains("double"));
        assert!(complete.source_text.contains("x * 2"));
    }

    #[test]
    fn test_error_handling_for_invalid_syntax() {
        let parser = AstRustParser::new();
        let invalid_source = "fn invalid syntax here {";

        let result = AstParser::parse_source(&parser, invalid_source);
        assert!(result.is_err(), "Should return error for invalid syntax");
    }

    #[test]
    fn test_empty_source_handling() {
        let parser = AstRustParser::new();
        let empty_source = "";

        let result = AstParser::parse_source(&parser, empty_source).unwrap();
        assert!(result.is_empty(), "Empty source should produce empty result");
    }
}
