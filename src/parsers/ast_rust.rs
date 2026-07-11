//! AST-based Rust parser that extracts raw AST blocks without formatting

use crate::core::{
    ast_block::{AstBlock, AstBlockType},
    Language, SemanticBlock, SemanticBlockType, Token, TokenType,
};
use crate::parsers::{
    ast_parser::{AstParseConfig, AstParser},
    traits::{
        HighlightStyle, LanguageParser, ParseConfig, ParseResult, ParseStats, SyntaxHighlighter,
    },
};
use crate::Result;
use quote::quote;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Arm, Expr, ExprForLoop, ExprIf, ExprLoop, ExprMatch, ExprWhile, ImplItem, Item, ItemEnum,
    ItemFn, ItemImpl, ItemStruct, ItemUse, Stmt,
};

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
    fn extract_ast_blocks_raw(
        &self,
        source: &str,
        config: &AstParseConfig,
    ) -> Result<Vec<AstBlock>> {
        // Parse the source into AST
        let syntax_tree = syn::parse_file(source)?;

        // Use visitor to extract raw AST blocks
        let mut extractor = RawAstExtractor::new(source, config.clone());
        extractor.visit_file(&syntax_tree);

        // Apply max_block_size filtering if configured
        let blocks = if let Some(max_size) = config.max_block_size {
            self.filter_by_max_block_size(extractor.blocks, max_size)
        } else {
            extractor.blocks
        };

        Ok(blocks)
    }

    /// Filter blocks that exceed max_block_size
    fn filter_by_max_block_size(&self, blocks: Vec<AstBlock>, max_size: usize) -> Vec<AstBlock> {
        blocks
            .into_iter()
            .filter(|block| block.source_text.len() <= max_size)
            .collect()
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
            if source_line.trim().starts_with(first_line)
                || first_line.starts_with(source_line.trim())
            {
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
        let sig_text = format!("{} {{}}", quote!(#item_sig));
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

    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        if self.config.include_control_blocks {
            self.extract_control_blocks_from_stmt(stmt);
        }
        syn::visit::visit_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        if self.config.include_control_blocks {
            self.extract_control_blocks_from_expr(expr);
        }
        syn::visit::visit_expr(self, expr);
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
                    let (start_line, end_line) =
                        self.get_item_line_range(&Item::Impl(item.clone()));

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

impl RawAstExtractor {
    /// Extract control blocks from a statement
    fn extract_control_blocks_from_stmt(&mut self, stmt: &Stmt) {
        if let Stmt::Expr(expr, _) = stmt {
            self.extract_control_blocks_from_expr(expr);
        }
    }

    /// Extract control blocks from an expression
    fn extract_control_blocks_from_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::ForLoop(for_loop) => self.extract_for_loop(for_loop),
            Expr::While(while_loop) => self.extract_while_loop(while_loop),
            Expr::Loop(loop_expr) => self.extract_infinite_loop(loop_expr),
            Expr::If(if_expr) => self.extract_if_statement(if_expr),
            Expr::Match(match_expr) => self.extract_match_expression(match_expr),
            _ => {}
        }
    }

    /// Extract a for loop as a compilable block
    fn extract_for_loop(&mut self, for_loop: &ExprForLoop) {
        let loop_text = format!("fn practice_for_loop() {{\n    {}\n}}", quote!(#for_loop));

        if let Some(max_size) = self.config.max_block_size {
            if loop_text.len() > max_size {
                return;
            }
        }

        let start_line = self.get_expr_start_line(&Expr::ForLoop(for_loop.clone()));
        let end_line = self.get_expr_end_line(&Expr::ForLoop(for_loop.clone()));

        let block = AstBlock::with_description(
            AstBlockType::ForLoop,
            Language::Rust,
            loop_text,
            start_line,
            end_line,
            format!("For loop over {}", quote!(#for_loop.pat)),
        );
        self.blocks.push(block);
    }

    /// Extract a while loop as a compilable block
    fn extract_while_loop(&mut self, while_loop: &ExprWhile) {
        let loop_text = format!(
            "fn practice_while_loop() {{\n    {}\n}}",
            quote!(#while_loop)
        );

        if let Some(max_size) = self.config.max_block_size {
            if loop_text.len() > max_size {
                return;
            }
        }

        let start_line = self.get_expr_start_line(&Expr::While(while_loop.clone()));
        let end_line = self.get_expr_end_line(&Expr::While(while_loop.clone()));

        let block = AstBlock::with_description(
            AstBlockType::WhileLoop,
            Language::Rust,
            loop_text,
            start_line,
            end_line,
            format!("While loop with condition: {}", quote!(#while_loop.cond)),
        );
        self.blocks.push(block);
    }

    /// Extract an infinite loop as a compilable block
    fn extract_infinite_loop(&mut self, loop_expr: &ExprLoop) {
        let loop_text = format!(
            "fn practice_infinite_loop() {{\n    {}\n}}",
            quote!(#loop_expr)
        );

        if let Some(max_size) = self.config.max_block_size {
            if loop_text.len() > max_size {
                return;
            }
        }

        let start_line = self.get_expr_start_line(&Expr::Loop(loop_expr.clone()));
        let end_line = self.get_expr_end_line(&Expr::Loop(loop_expr.clone()));

        let block = AstBlock::with_description(
            AstBlockType::InfiniteLoop,
            Language::Rust,
            loop_text,
            start_line,
            end_line,
            "Infinite loop".to_string(),
        );
        self.blocks.push(block);
    }

    /// Extract an if statement as a compilable block
    fn extract_if_statement(&mut self, if_expr: &ExprIf) {
        let if_text = format!(
            "fn practice_if_statement() {{\n    {}\n}}",
            quote!(#if_expr)
        );

        if let Some(max_size) = self.config.max_block_size {
            if if_text.len() > max_size {
                return;
            }
        }

        let start_line = self.get_expr_start_line(&Expr::If(if_expr.clone()));
        let end_line = self.get_expr_end_line(&Expr::If(if_expr.clone()));

        let (block_type, description) = match &*if_expr.cond {
            Expr::Let(_) => (
                AstBlockType::IfLetStatement,
                format!("If-let statement: {}", quote!(#if_expr.cond)),
            ),
            _ => (
                AstBlockType::IfStatement,
                format!("If statement with condition: {}", quote!(#if_expr.cond)),
            ),
        };

        let block = AstBlock::with_description(
            block_type,
            Language::Rust,
            if_text,
            start_line,
            end_line,
            description,
        );
        self.blocks.push(block);
    }

    /// Extract a match expression as a compilable block
    fn extract_match_expression(&mut self, match_expr: &ExprMatch) {
        let match_text = format!(
            "fn practice_match_expression() -> i32 {{\n    {}\n}}",
            quote!(#match_expr)
        );

        if let Some(max_size) = self.config.max_block_size {
            if match_text.len() > max_size {
                return;
            }
        }

        let start_line = self.get_expr_start_line(&Expr::Match(match_expr.clone()));
        let end_line = self.get_expr_end_line(&Expr::Match(match_expr.clone()));

        let block = AstBlock::with_description(
            AstBlockType::MatchExpression,
            Language::Rust,
            match_text,
            start_line,
            end_line,
            format!("Match expression on: {}", quote!(#match_expr.expr)),
        );
        self.blocks.push(block);

        if self.config.separate_match_arms {
            for arm in &match_expr.arms {
                self.extract_match_arm(arm, match_expr);
            }
        }
    }

    /// Extract a match arm as a compilable block
    fn extract_match_arm(&mut self, arm: &Arm, match_expr: &ExprMatch) {
        let arm_text = format!(
            "fn practice_match_arm() -> i32 {{\n    match {} {{\n        {},\n        _ => 0,\n    }}\n}}",
            quote!(#match_expr.expr),
            quote!(#arm)
        );

        if let Some(max_size) = self.config.max_block_size {
            if arm_text.len() > max_size {
                return;
            }
        }

        let block = AstBlock::with_description(
            AstBlockType::MatchArm,
            Language::Rust,
            arm_text,
            1, // Placeholder line number
            1, // Placeholder line number
            format!("Match arm: {}", quote!(#arm.pat)),
        );
        self.blocks.push(block);
    }

    /// Get the starting line number for an expression (placeholder implementation)
    fn get_expr_start_line(&self, _expr: &Expr) -> usize {
        1 // TODO: Implement proper line number extraction from spans
    }

    /// Get the ending line number for an expression (placeholder implementation)
    fn get_expr_end_line(&self, _expr: &Expr) -> usize {
        1 // TODO: Implement proper line number extraction from spans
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
            include_control_blocks: true,
            separate_match_arms: false,
        };

        // Extract raw AST blocks (already includes max_block_size filtering)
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

    fn group_into_blocks(
        &self,
        tokens: Vec<Token>,
        _config: &ParseConfig,
    ) -> Result<Vec<SemanticBlock>> {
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

        let has_complete = result
            .iter()
            .any(|b| matches!(b.block_type, AstBlockType::CompleteFunction));
        let has_signature = result
            .iter()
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

        let has_struct = result
            .iter()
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

        let has_enum = result
            .iter()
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

        let method_count = result
            .iter()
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
        let block_types: Vec<_> = result.iter().map(|b| b.block_type).collect();

        let has_struct = block_types.contains(&AstBlockType::StructDefinition);
        let has_method = block_types.contains(&AstBlockType::MethodDefinition);
        let has_function = block_types.contains(&AstBlockType::FunctionSignature)
            || block_types.contains(&AstBlockType::FunctionBody);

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
            assert!(
                !block.source_text.trim().is_empty(),
                "All blocks should have non-empty content"
            );
            assert!(
                block.source_text.len() > 1,
                "Blocks should contain substantial text"
            );
        }
    }

    #[test]
    fn test_max_block_size_filtering() {
        let parser = AstRustParser::new();
        let source = r#"fn very_long_function() -> String {
    let mut result = String::new();
    result.push_str("This is a very long function");
    result.push_str(" that should be filtered out");
    result.push_str(" when max_block_size is set to a small value");
    result.push_str(" like 50 characters per block");
    result
}

fn short() {
    42
}"#;

        // Create config with small max_block_size
        let config = AstParseConfig::new().with_max_block_size(Some(50));
        let ast_blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        // All blocks should be under the max size
        for block in &ast_blocks {
            assert!(
                block.source_text.len() <= 50,
                "Block size {} should be under max_block_size",
                block.source_text.len()
            );
        }

        // Should still have some blocks (the short ones)
        assert!(
            !ast_blocks.is_empty(),
            "Should have some blocks that pass the filter"
        );
    }

    #[test]
    fn test_max_block_size_disabled() {
        let parser = AstRustParser::new();
        let source = r#"fn long_function() -> String {
    let result = "very long string that would normally be filtered".to_string();
    result
}"#;

        // Test with max_block_size disabled
        let config = AstParseConfig::new().with_max_block_size(None);
        let blocks_unlimited = parser.extract_ast_blocks_raw(source, &config).unwrap();

        // Test with max_block_size enabled (small limit)
        let config_limited = AstParseConfig::new().with_max_block_size(Some(50));
        let blocks_limited = parser
            .extract_ast_blocks_raw(source, &config_limited)
            .unwrap();

        // Should have more or equal blocks when unlimited (no filtering)
        assert!(
            blocks_unlimited.len() >= blocks_limited.len(),
            "Unlimited should have more or equal blocks than limited"
        );
    }

    #[test]
    fn test_filtered_blocks_preserve_metadata() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() -> bool {
    true
}

fn test_function_with_very_long_implementation() -> Result<String, Error> {
    let step1 = "first step of processing";
    let step2 = "second step of processing";
    let step3 = "third step of processing";
    let step4 = "fourth step of processing";
    Ok(format!("{} {} {} {}", step1, step2, step3, step4))
}"#;

        let config = AstParseConfig::new().with_max_block_size(Some(50));
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        // All remaining blocks should preserve metadata
        for block in &blocks {
            // Should preserve language
            assert_eq!(block.language, Language::Rust);

            // Should have valid line ranges
            assert!(block.start_line > 0);
            assert!(block.end_line >= block.start_line);

            // Should have description
            assert!(block.description.is_some());

            // Should be within size limit
            assert!(
                block.source_text.len() <= 50,
                "Block should be within size limit"
            );
        }
    }

    #[test]
    fn test_very_small_max_block_size() {
        let parser = AstRustParser::new();
        let source = r#"fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn x() {
    1
}"#;

        // Test with extremely small max_block_size
        let config = AstParseConfig::new().with_max_block_size(Some(20));
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        // Each remaining block should be within size limit
        for block in &blocks {
            assert!(
                block.source_text.len() <= 20,
                "Block size {} should be under limit",
                block.source_text.len()
            );
            assert!(
                !block.source_text.trim().is_empty(),
                "Filtered blocks should not be empty"
            );
        }

        // May have very few or no blocks with such a small limit
        // but should handle the edge case gracefully without panicking
    }

    #[test]
    fn test_max_block_size_integration() {
        let parser = AstRustParser::new();
        let source = r#"fn small() { 42 }

fn medium_function() -> String {
    let result = "medium".to_string();
    result
}

fn very_long_function_that_exceeds_limits() -> String {
    let step1 = "This is a very long function";
    let step2 = "that contains multiple statements";
    let step3 = "and should be filtered out";
    let step4 = "when max_block_size is set";
    format!("{} {} {} {}", step1, step2, step3, step4)
}"#;

        // Test with no limit
        let config_unlimited = AstParseConfig::new().with_max_block_size(None);
        let blocks_unlimited = parser
            .extract_ast_blocks_raw(source, &config_unlimited)
            .unwrap();

        // Test with moderate limit
        let config_moderate = AstParseConfig::new().with_max_block_size(Some(100));
        let blocks_moderate = parser
            .extract_ast_blocks_raw(source, &config_moderate)
            .unwrap();

        // Test with strict limit
        let config_strict = AstParseConfig::new().with_max_block_size(Some(30));
        let blocks_strict = parser
            .extract_ast_blocks_raw(source, &config_strict)
            .unwrap();

        // Should have progressively fewer blocks as limit gets stricter
        assert!(blocks_unlimited.len() >= blocks_moderate.len());
        assert!(blocks_moderate.len() >= blocks_strict.len());

        // All remaining blocks should respect size limits
        for block in &blocks_moderate {
            assert!(
                block.source_text.len() <= 100,
                "Moderate limit: block size {} exceeds 100",
                block.source_text.len()
            );
        }

        for block in &blocks_strict {
            assert!(
                block.source_text.len() <= 30,
                "Strict limit: block size {} exceeds 30",
                block.source_text.len()
            );
        }
    }

    #[test]
    fn test_ast_parser_trait_interface() {
        let parser = AstRustParser::new();
        let source = r#"fn small() { 42 }

fn very_long_function_that_should_be_filtered_with_default_config() -> String {
    let step1 = "This is a very long function";
    let step2 = "that contains multiple statements";
    let step3 = "and should be filtered by default config";
    let step4 = "which has max_block_size of 500";
    format!("{} {} {} {}", step1, step2, step3, step4)
}"#;

        // Test using the AstParser trait interface (uses default config)
        let blocks = AstParser::parse_source(&parser, source).unwrap();

        // Should apply default max_block_size filtering (500 characters)
        for block in &blocks {
            assert!(
                block.source_text.len() <= 500,
                "Block size {} should be under default max_block_size (500)",
                block.source_text.len()
            );
        }

        // Should still have some blocks
        assert!(
            !blocks.is_empty(),
            "Should have some blocks with default config"
        );
    }

    #[test]
    fn test_block_descriptions_exist() {
        let parser = AstRustParser::new();
        let source = r#"fn calculate(x: i32) -> i32 {
    x * 2
}"#;

        let result = AstParser::parse_source(&parser, source).unwrap();

        for block in &result {
            assert!(
                block.description.is_some(),
                "All blocks should have descriptions"
            );

            if let Some(desc) = &block.description {
                assert!(!desc.trim().is_empty(), "Descriptions should not be empty");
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

        let signature = result
            .iter()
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

        let complete = result
            .iter()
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
        assert!(
            result.is_empty(),
            "Empty source should produce empty result"
        );
    }

    #[test]
    fn test_control_blocks_extraction_enabled() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() {
    for i in 0..10 {
        println!("{}", i);
    }

    while let Some(value) = Some(42) {
        break;
    }

    loop {
        continue;
    }

    if x > 0 {
        return x;
    }

    match value {
        Some(v) => v,
        None => 0,
    }
}"#;

        let config = AstParseConfig::new().with_control_blocks(true);
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        // Should extract function + control blocks
        let control_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| {
                matches!(
                    block.block_type,
                    AstBlockType::ForLoop
                        | AstBlockType::WhileLoop
                        | AstBlockType::InfiniteLoop
                        | AstBlockType::IfStatement
                        | AstBlockType::MatchExpression
                )
            })
            .collect();

        assert!(
            !control_blocks.is_empty(),
            "Should extract control flow blocks"
        );

        // Should have at least one of each type
        let has_for = blocks
            .iter()
            .any(|b| matches!(b.block_type, AstBlockType::ForLoop));
        let has_while = blocks
            .iter()
            .any(|b| matches!(b.block_type, AstBlockType::WhileLoop));
        let has_loop = blocks
            .iter()
            .any(|b| matches!(b.block_type, AstBlockType::InfiniteLoop));
        let has_if = blocks
            .iter()
            .any(|b| matches!(b.block_type, AstBlockType::IfStatement));
        let has_match = blocks
            .iter()
            .any(|b| matches!(b.block_type, AstBlockType::MatchExpression));

        assert!(has_for, "Should extract for loop");
        assert!(has_while, "Should extract while loop");
        assert!(has_loop, "Should extract infinite loop");
        assert!(has_if, "Should extract if statement");
        assert!(has_match, "Should extract match expression");
    }

    #[test]
    fn test_control_blocks_extraction_disabled() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() {
    for i in 0..10 {
        println!("{}", i);
    }

    if x > 0 {
        return x;
    }
}"#;

        let config = AstParseConfig::new().with_control_blocks(false);
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        // Should NOT extract control blocks when disabled
        let control_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| {
                matches!(
                    block.block_type,
                    AstBlockType::ForLoop
                        | AstBlockType::WhileLoop
                        | AstBlockType::InfiniteLoop
                        | AstBlockType::IfStatement
                        | AstBlockType::MatchExpression
                )
            })
            .collect();

        assert!(
            control_blocks.is_empty(),
            "Should not extract control blocks when disabled"
        );

        // Should still extract function blocks
        let function_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| {
                matches!(
                    block.block_type,
                    AstBlockType::CompleteFunction | AstBlockType::FunctionSignature
                )
            })
            .collect();

        assert!(
            !function_blocks.is_empty(),
            "Should still extract function blocks"
        );
    }

    #[test]
    fn test_control_blocks_respect_max_block_size() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() {
    for i in 0..1000000000000000000000000000000000000000000000000000000000000000000000000 {
        println!("Very long for loop that should be filtered out due to size");
        println!("Even more text to make this block very large");
        println!("And even more text to exceed the max block size limit");
    }

    for i in 0..5 {
        println!("{}", i);
    }
}"#;

        let config = AstParseConfig::new()
            .with_control_blocks(true)
            .with_max_block_size(Some(100));
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        let for_loops: Vec<_> = blocks
            .iter()
            .filter(|block| matches!(block.block_type, AstBlockType::ForLoop))
            .collect();

        // Should have at least one for loop (the short one)
        assert!(!for_loops.is_empty(), "Should have some for loops");

        // All control blocks should respect size limit
        for block in &blocks {
            if matches!(
                block.block_type,
                AstBlockType::ForLoop
                    | AstBlockType::WhileLoop
                    | AstBlockType::InfiniteLoop
                    | AstBlockType::IfStatement
                    | AstBlockType::MatchExpression
            ) {
                assert!(
                    block.source_text.len() <= 100,
                    "Control block size {} exceeds limit 100",
                    block.source_text.len()
                );
            }
        }
    }

    #[test]
    fn test_if_let_statement_detection() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() {
    if let Some(value) = option {
        println!("{}", value);
    }

    if condition {
        println!("regular if");
    }
}"#;

        let config = AstParseConfig::new().with_control_blocks(true);
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        let if_let_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| matches!(block.block_type, AstBlockType::IfLetStatement))
            .collect();

        let if_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| matches!(block.block_type, AstBlockType::IfStatement))
            .collect();

        assert!(!if_let_blocks.is_empty(), "Should extract if-let statement");
        assert!(!if_blocks.is_empty(), "Should extract regular if statement");
    }

    #[test]
    fn test_match_arms_extraction() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() {
    match value {
        Some(x) => x + 1,
        None => 0,
        _ => panic!(),
    }
}"#;

        // Test with separate match arms enabled
        let config = AstParseConfig::new()
            .with_control_blocks(true)
            .with_separate_match_arms(true);
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        let match_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| matches!(block.block_type, AstBlockType::MatchExpression))
            .collect();

        let match_arm_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| matches!(block.block_type, AstBlockType::MatchArm))
            .collect();

        assert!(!match_blocks.is_empty(), "Should extract match expression");
        assert!(
            !match_arm_blocks.is_empty(),
            "Should extract individual match arms when enabled"
        );

        // Test with separate match arms disabled
        let config_no_arms = AstParseConfig::new()
            .with_control_blocks(true)
            .with_separate_match_arms(false);
        let blocks_no_arms = parser
            .extract_ast_blocks_raw(source, &config_no_arms)
            .unwrap();

        let match_arm_blocks_disabled: Vec<_> = blocks_no_arms
            .iter()
            .filter(|block| matches!(block.block_type, AstBlockType::MatchArm))
            .collect();

        assert!(
            match_arm_blocks_disabled.is_empty(),
            "Should not extract match arms when disabled"
        );
    }

    #[test]
    fn test_control_blocks_have_descriptions() {
        let parser = AstRustParser::new();
        let source = r#"fn test_function() {
    for item in items {
        process(item);
    }

    while condition {
        work();
    }

    match result {
        Ok(value) => value,
        Err(_) => default,
    }
}"#;

        let config = AstParseConfig::new().with_control_blocks(true);
        let blocks = parser.extract_ast_blocks_raw(source, &config).unwrap();

        let control_blocks: Vec<_> = blocks
            .iter()
            .filter(|block| {
                matches!(
                    block.block_type,
                    AstBlockType::ForLoop | AstBlockType::WhileLoop | AstBlockType::MatchExpression
                )
            })
            .collect();

        assert!(!control_blocks.is_empty(), "Should have control blocks");

        for block in control_blocks {
            assert!(
                block.description.is_some(),
                "Control block should have description: {:?}",
                block.block_type
            );

            let description = block.description.as_ref().unwrap();
            assert!(!description.is_empty(), "Description should not be empty");

            // Check that descriptions contain relevant information
            match block.block_type {
                AstBlockType::ForLoop => {
                    assert!(
                        description.contains("For loop"),
                        "For loop description should mention 'For loop': {}",
                        description
                    );
                }
                AstBlockType::WhileLoop => {
                    assert!(
                        description.contains("While loop"),
                        "While loop description should mention 'While loop': {}",
                        description
                    );
                }
                AstBlockType::MatchExpression => {
                    assert!(
                        description.contains("Match expression"),
                        "Match description should mention 'Match expression': {}",
                        description
                    );
                }
                _ => {}
            }
        }
    }
}
