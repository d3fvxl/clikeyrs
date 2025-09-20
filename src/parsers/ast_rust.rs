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
    source: String,
    source_lines: Vec<String>,
    config: AstParseConfig,
    blocks: Vec<AstBlock>,
}

impl RawAstExtractor {
    fn new(source: &str, config: AstParseConfig) -> Self {
        Self {
            source: source.to_string(),
            source_lines: source.lines().map(|s| s.to_string()).collect(),
            config,
            blocks: Vec::new(),
        }
    }

    /// Extract source text for a given span
    fn extract_source_text(&self, start_line: usize, end_line: usize) -> String {
        if start_line == 0 || end_line == 0 || start_line > self.source_lines.len() {
            return String::new();
        }

        let start_idx = (start_line - 1).min(self.source_lines.len() - 1);
        let end_idx = (end_line - 1).min(self.source_lines.len() - 1);

        self.source_lines[start_idx..=end_idx].join("\n")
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
        let span = match item {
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

    /// Create an AstBlock from item information
    fn create_ast_block(
        &self,
        block_type: AstBlockType,
        start_line: usize,
        end_line: usize,
        description: Option<String>,
    ) -> AstBlock {
        let source_text = self.extract_source_text(start_line, end_line);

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

    /// Extract function-related blocks
    fn extract_function_blocks(&mut self, func: &ItemFn, start_line: usize, end_line: usize) {
        if self.config.separate_signatures {
            // Extract signature separately
            let sig_end_line = self.find_signature_end_line(start_line);
            let signature_block = self.create_ast_block(
                AstBlockType::FunctionSignature,
                start_line,
                sig_end_line,
                Some(format!("Function signature: {}", func.sig.ident)),
            );
            self.blocks.push(signature_block);

            // Extract body separately if it exists
            if sig_end_line < end_line {
                let body_block = self.create_ast_block(
                    AstBlockType::FunctionBody,
                    sig_end_line + 1,
                    end_line,
                    Some(format!("Function body: {}", func.sig.ident)),
                );
                self.blocks.push(body_block);
            }
        } else {
            // Extract complete function
            let complete_block = self.create_ast_block(
                AstBlockType::CompleteFunction,
                start_line,
                end_line,
                Some(format!("Complete function: {}", func.sig.ident)),
            );
            self.blocks.push(complete_block);
        }
    }

    /// Find the end line of a function signature
    fn find_signature_end_line(&self, start_line: usize) -> usize {
        if start_line == 0 || start_line > self.source_lines.len() {
            return start_line;
        }

        let start_idx = start_line - 1;
        for (idx, line) in self.source_lines[start_idx..].iter().enumerate() {
            if line.trim_end().ends_with('{') {
                return start_line + idx;
            }
        }

        start_line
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
    fn test_ast_parser_creation() {
        let parser = AstRustParser::new();
        assert_eq!(AstParser::supported_language(&parser), Language::Rust);
    }

    #[test]
    fn test_simple_function_extraction() {
        let parser = AstRustParser::new();
        let source = r#"fn add(a: i32, b: i32) -> i32 {
    a + b
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should extract function signature and body separately by default
        assert_eq!(result.len(), 2);

        let signature_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionSignature))
            .expect("Should have function signature block");

        let body_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionBody))
            .expect("Should have function body block");

        // Signature should contain function declaration
        assert!(signature_block.source_text.contains("fn add"));
        assert!(signature_block.source_text.contains("-> i32"));

        // Body should contain the implementation
        assert!(body_block.source_text.contains("a + b"));
    }

    #[test]
    fn test_struct_definition_extraction() {
        let parser = AstRustParser::new();
        let source = r#"pub struct User {
    name: String,
    email: String,
    age: u32,
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let struct_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::StructDefinition))
            .expect("Should have struct definition block");

        assert!(struct_block.source_text.contains("struct User"));
        assert!(struct_block.source_text.contains("name: String"));
        assert!(struct_block.source_text.contains("email: String"));
        assert!(struct_block.source_text.contains("age: u32"));
    }

    #[test]
    fn test_enum_definition_extraction() {
        let parser = AstRustParser::new();
        let source = r#"enum Color {
    Red,
    Green,
    Blue,
    Rgb(u8, u8, u8),
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let enum_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::EnumDefinition))
            .expect("Should have enum definition block");

        assert!(enum_block.source_text.contains("enum Color"));
        assert!(enum_block.source_text.contains("Red"));
        assert!(enum_block.source_text.contains("Rgb(u8, u8, u8)"));
    }

    #[test]
    fn test_impl_block_with_methods() {
        let parser = AstRustParser::new();
        let source = r#"impl User {
    pub fn new(name: String, email: String) -> Self {
        Self { name, email, age: 0 }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    fn set_age(&mut self, age: u32) {
        self.age = age;
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should have individual method blocks
        let method_blocks: Vec<_> = result.iter()
            .filter(|b| matches!(b.block_type, AstBlockType::MethodDefinition))
            .collect();

        assert_eq!(method_blocks.len(), 3, "Should have 3 method blocks");

        // Check that method names are in descriptions
        let method_names: Vec<&str> = method_blocks.iter()
            .filter_map(|b| b.description.as_ref())
            .map(|d| d.as_str())
            .collect();

        assert!(method_names.iter().any(|n| n.contains("new")));
        assert!(method_names.iter().any(|n| n.contains("get_name")));
        assert!(method_names.iter().any(|n| n.contains("set_age")));
    }

    #[test]
    fn test_complex_function_with_control_flow() {
        let parser = AstRustParser::new();
        let source = r#"fn fibonacci(n: u32) -> u32 {
    if n <= 1 {
        n
    } else {
        fibonacci(n - 1) + fibonacci(n - 2)
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should separate signature from body
        let signature_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionSignature))
            .expect("Should have function signature");

        let body_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionBody))
            .expect("Should have function body");

        // Signature should be clean and readable
        assert!(signature_block.source_text.contains("fn fibonacci(n: u32) -> u32"));

        // Body should contain the algorithm
        assert!(body_block.source_text.contains("if n <= 1"));
        assert!(body_block.source_text.contains("fibonacci(n - 1) + fibonacci(n - 2)"));
    }

    #[test]
    fn test_multiple_top_level_items() {
        let parser = AstRustParser::new();
        let source = r#"use std::collections::HashMap;

const MAX_SIZE: usize = 1000;

pub struct Cache {
    data: HashMap<String, String>,
}

impl Cache {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }
}

fn main() {
    let cache = Cache::new();
    println!("Cache created");
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should identify different types of blocks
        let block_types: Vec<AstBlockType> = result.iter()
            .map(|b| b.block_type)
            .collect();

        // Should have struct, impl with method, and main function
        assert!(block_types.contains(&AstBlockType::StructDefinition));
        assert!(block_types.contains(&AstBlockType::MethodDefinition));
        assert!(block_types.contains(&AstBlockType::FunctionSignature));
        assert!(block_types.contains(&AstBlockType::FunctionBody));
    }

    #[test]
    fn test_generic_function_extraction() {
        let parser = AstRustParser::new();
        let source = r#"fn generic_function<T: Clone + Debug>(item: T, count: usize) -> Vec<T>
where
    T: Send + Sync,
{
    vec![item; count]
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let signature_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionSignature))
            .expect("Should extract generic function signature");

        // Should preserve generic constraints and where clause
        assert!(signature_block.source_text.contains("<T: Clone + Debug>"));
        assert!(signature_block.source_text.contains("where"));
        assert!(signature_block.source_text.contains("T: Send + Sync"));
    }

    #[test]
    fn test_trait_definition_extraction() {
        let parser = AstRustParser::new();
        let source = r#"pub trait Drawable {
    fn draw(&self);
    fn area(&self) -> f64;

    fn description(&self) -> String {
        format!("Area: {}", self.area())
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should extract trait as a single logical unit
        assert!(!result.is_empty());

        // The trait should be preserved as a coherent block
        let trait_content = result.iter()
            .map(|b| &b.source_text)
            .find(|content| content.contains("trait Drawable"))
            .expect("Should contain trait definition");

        assert!(trait_content.contains("fn draw(&self)"));
        assert!(trait_content.contains("fn area(&self) -> f64"));
        assert!(trait_content.contains("fn description(&self)"));
    }

    #[test]
    fn test_macro_definition_extraction() {
        let parser = AstRustParser::new();
        let source = r#"macro_rules! debug_print {
    ($($arg:tt)*) => {
        if cfg!(debug_assertions) {
            println!($($arg)*);
        }
    };
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should handle macro definitions appropriately
        assert!(!result.is_empty());

        // Should preserve macro structure
        let has_macro_content = result.iter()
            .any(|b| b.source_text.contains("macro_rules!"));

        assert!(has_macro_content, "Should extract macro definition");
    }

    #[test]
    fn test_natural_code_readability() {
        let parser = AstRustParser::new();
        let source = r#"/// Calculates the factorial of a number
///
/// # Examples
/// ```
/// assert_eq!(factorial(5), 120);
/// ```
pub fn factorial(n: u64) -> u64 {
    match n {
        0 | 1 => 1,
        _ => n * factorial(n - 1),
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let signature_block = result.iter()
            .find(|b| matches!(b.block_type, AstBlockType::FunctionSignature))
            .expect("Should have signature block");

        // Signature should look natural and be useful for typing practice
        let sig_text = &signature_block.source_text;
        assert!(sig_text.contains("pub fn factorial(n: u64) -> u64"));

        // Should not contain AST artifacts or token stream formatting
        assert!(!sig_text.contains("#["));
        assert!(!sig_text.contains("TokenStream"));
        assert!(!sig_text.contains("proc_macro"));

        // Should maintain proper Rust formatting
        let lines: Vec<&str> = sig_text.lines().collect();
        assert!(lines.iter().any(|line| !line.is_empty()), "Should have content");
    }

    #[test]
    fn test_real_world_code_pattern() {
        let parser = AstRustParser::new();
        let source = r#"#[derive(Debug, Clone, PartialEq)]
pub struct HttpResponse {
    pub status_code: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn new(status_code: u16) -> Self {
        Self {
            status_code,
            headers: HashMap::new(),
            body: Vec::new(),
        }
    }

    pub fn with_body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = body.into();
        self
    }

    pub fn add_header(&mut self, key: String, value: String) {
        self.headers.insert(key, value);
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        // Should extract meaningful chunks for typing practice
        let struct_blocks: Vec<_> = result.iter()
            .filter(|b| matches!(b.block_type, AstBlockType::StructDefinition))
            .collect();

        let method_blocks: Vec<_> = result.iter()
            .filter(|b| matches!(b.block_type, AstBlockType::MethodDefinition))
            .collect();

        assert_eq!(struct_blocks.len(), 1, "Should have one struct");
        assert_eq!(method_blocks.len(), 3, "Should have three methods");

        // Each block should be a meaningful unit for practice
        for block in &result {
            assert!(!block.source_text.trim().is_empty(), "No empty blocks");
            assert!(block.source_text.len() > 10, "Blocks should be substantial");

            // Should have reasonable line counts for typing practice
            let line_count = block.source_text.lines().count();
            assert!(line_count >= 1, "Should have at least one line");
            assert!(line_count <= 50, "Should not be too long for practice");
        }
    }

    #[test]
    fn test_block_descriptions_are_meaningful() {
        let parser = AstRustParser::new();
        let source = r#"impl Calculator {
    pub fn add(&self, a: f64, b: f64) -> f64 {
        a + b
    }

    pub fn multiply(&self, a: f64, b: f64) -> f64 {
        a * b
    }
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        let method_blocks: Vec<_> = result.iter()
            .filter(|b| matches!(b.block_type, AstBlockType::MethodDefinition))
            .collect();

        for method_block in method_blocks {
            let description = method_block.description.as_ref()
                .expect("Methods should have descriptions");

            // Descriptions should be informative
            assert!(description.contains("Method:"), "Should identify as method");
            assert!(description.len() > 5, "Should be descriptive");

            // Should help identify the specific method
            if method_block.source_text.contains("add") {
                assert!(description.contains("add"));
            }
            if method_block.source_text.contains("multiply") {
                assert!(description.contains("multiply"));
            }
        }
    }
}
