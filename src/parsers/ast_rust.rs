//! AST-based Rust parser using syn for accurate semantic block extraction

use crate::core::{Language, SemanticBlock, SemanticBlockType, Token, TokenType};
use crate::parsers::traits::{LanguageParser, ParseConfig, ParseResult, ParseStats, SyntaxHighlighter, HighlightStyle, BlockGranularity};
use crate::Result;
use syn::{File, Item, Stmt};
use syn::visit::Visit;
use proc_macro2::TokenTree;
use quote::ToTokens;

/// AST-based Rust parser that provides semantic understanding of code structure
pub struct AstRustParser {
    // Remove cache to avoid thread safety issues with syn types
}

impl Default for AstRustParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AstRustParser {
    /// Create a new AST Rust parser
    pub fn new() -> Self {
        Self {}
    }

    /// Parse source code into a syn AST
    fn parse_ast(&self, source: &str) -> Result<File> {
        syn::parse_file(source)
            .map_err(|e| crate::Error::Parse(format!("AST parsing failed: {}", e)))
    }

    /// Extract semantic blocks from the AST based on configuration
    fn extract_semantic_blocks(&self, file: &File, config: &ParseConfig) -> Result<Vec<SemanticBlock>> {
        let mut blocks = Vec::new();
        let mut extractor = BlockExtractor::new(config);

        // Visit all items in the file
        for item in &file.items {
            extractor.visit_item(item);
        }

        blocks.extend(extractor.blocks);
        Ok(blocks)
    }

    /// Extract function signature as a separate block
    fn extract_function_signature(&self, item_fn: &syn::ItemFn) -> Option<SemanticBlock> {
        let mut sig_tokens = Vec::new();

        // Extract visibility, function keyword, name, generics, parameters, and return type
        let sig_stream = quote::quote! {
            #item_fn.vis fn #item_fn.sig.ident #item_fn.sig.generics (#item_fn.sig.inputs) #item_fn.sig.output
        };

        for (i, token_tree) in sig_stream.into_iter().enumerate() {
            if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                sig_tokens.push(token);
            }
        }

        if !sig_tokens.is_empty() {
            Some(SemanticBlock::new(sig_tokens, SemanticBlockType::FunctionSignature))
        } else {
            None
        }
    }

    /// Extract function body as a separate block
    fn extract_function_body(&self, item_fn: &syn::ItemFn) -> Option<SemanticBlock> {
        let mut body_tokens = Vec::new();

        // Extract just the function body
        let body_stream = item_fn.block.to_token_stream();

        for (i, token_tree) in body_stream.into_iter().enumerate() {
            if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                body_tokens.push(token);
            }
        }

        if !body_tokens.is_empty() {
            Some(SemanticBlock::new(body_tokens, SemanticBlockType::FunctionBody))
        } else {
            None
        }
    }

    /// Extract individual methods from impl block
    fn extract_impl_methods(&self, item_impl: &syn::ItemImpl) -> Vec<SemanticBlock> {
        let mut method_blocks = Vec::new();

        for item in &item_impl.items {
            if let syn::ImplItem::Fn(method) = item {
                let method_stream = method.to_token_stream();
                let mut method_tokens = Vec::new();

                for (i, token_tree) in method_stream.into_iter().enumerate() {
                    if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                        method_tokens.push(token);
                    }
                }

                if !method_tokens.is_empty() {
                    method_blocks.push(SemanticBlock::new(method_tokens, SemanticBlockType::MethodDefinition));
                }
            }
        }

        method_blocks
    }

    /// Extract struct fields as a separate block
    fn extract_struct_fields(&self, item_struct: &syn::ItemStruct) -> Option<SemanticBlock> {
        let mut field_tokens = Vec::new();

        match &item_struct.fields {
            syn::Fields::Named(fields) => {
                let fields_stream = fields.to_token_stream();
                for (i, token_tree) in fields_stream.into_iter().enumerate() {
                    if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                        field_tokens.push(token);
                    }
                }
            },
            syn::Fields::Unnamed(fields) => {
                let fields_stream = fields.to_token_stream();
                for (i, token_tree) in fields_stream.into_iter().enumerate() {
                    if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                        field_tokens.push(token);
                    }
                }
            },
            syn::Fields::Unit => {
                // Unit structs have no fields
                return None;
            }
        }

        if !field_tokens.is_empty() {
            Some(SemanticBlock::new(field_tokens, SemanticBlockType::StructFields))
        } else {
            None
        }
    }

    /// Extract match arms as separate blocks from expressions
    fn extract_match_arms(&self, expr: &syn::Expr) -> Vec<SemanticBlock> {
        let mut match_blocks = Vec::new();

        if let syn::Expr::Match(expr_match) = expr {
            for arm in &expr_match.arms {
                let arm_stream = arm.to_token_stream();
                let mut arm_tokens = Vec::new();

                for (i, token_tree) in arm_stream.into_iter().enumerate() {
                    if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                        arm_tokens.push(token);
                    }
                }

                if !arm_tokens.is_empty() {
                    match_blocks.push(SemanticBlock::new(arm_tokens, SemanticBlockType::MatchArms));
                }
            }
        }

        match_blocks
    }

    /// Extract generic constraints from where clauses
    fn extract_generic_constraints(&self, generics: &syn::Generics) -> Option<SemanticBlock> {
        if let Some(where_clause) = &generics.where_clause {
            let mut constraint_tokens = Vec::new();

            let constraint_stream = where_clause.to_token_stream();
            for (i, token_tree) in constraint_stream.into_iter().enumerate() {
                if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                    constraint_tokens.push(token);
                }
            }

            if !constraint_tokens.is_empty() {
                return Some(SemanticBlock::new(constraint_tokens, SemanticBlockType::GenericConstraints));
            }
        }

        None
    }

    /// Extract enum variants as a separate block
    fn extract_enum_variants(&self, item_enum: &syn::ItemEnum) -> Option<SemanticBlock> {
        let mut variant_tokens = Vec::new();

        for variant in &item_enum.variants {
            let variant_stream = variant.to_token_stream();
            for (i, token_tree) in variant_stream.into_iter().enumerate() {
                if let Ok(token) = self.convert_token_tree_to_token(token_tree, 1, i) {
                    variant_tokens.push(token);
                }
            }
        }

        if !variant_tokens.is_empty() {
            Some(SemanticBlock::new(variant_tokens, SemanticBlockType::EnumVariants))
        } else {
            None
        }
    }

    /// Convert AST spans to source locations and extract tokens
    fn extract_tokens_from_ast(&self, file: &File, source: &str) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut token_extractor = TokenExtractor::new(source);

        // Visit the entire AST to extract tokens
        token_extractor.visit_file(file);
        tokens.extend(token_extractor.tokens);

        Ok(tokens)
    }

    /// Create semantic block from AST node
    fn create_block_from_item(&self, item: &Item, block_type: SemanticBlockType, _source: &str) -> Option<SemanticBlock> {
        // Create tokens from the item
        let tokens = self.tokenize_ast_node(item).unwrap_or_default();

        if tokens.is_empty() {
            return None;
        }

        Some(SemanticBlock::new(tokens, block_type))
    }

    /// Tokenize a single AST node
    fn tokenize_ast_node(&self, item: &Item) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        // Convert the AST node to a token stream and then to our Token representation
        let token_stream = item.to_token_stream();

        for (i, token_tree) in token_stream.into_iter().enumerate() {
            let token = self.convert_token_tree_to_token(token_tree, i + 1, 0)?;
            tokens.push(token);
        }

        Ok(tokens)
    }

    /// Convert proc_macro2::TokenTree to our Token type
    fn convert_token_tree_to_token(&self, token_tree: TokenTree, line: usize, column: usize) -> Result<Token> {
        let (content, token_type) = match token_tree {
            TokenTree::Group(group) => {
                // Handle grouped tokens like { }, [ ], ( )
                let delim = match group.delimiter() {
                    proc_macro2::Delimiter::Parenthesis => ("(", ")"),
                    proc_macro2::Delimiter::Brace => ("{", "}"),
                    proc_macro2::Delimiter::Bracket => ("[", "]"),
                    proc_macro2::Delimiter::None => ("", ""),
                };
                (format!("{}{}{}", delim.0, group.stream(), delim.1), TokenType::Operator)
            },
            TokenTree::Ident(ident) => {
                let ident_str = ident.to_string();
                let token_type = if self.is_rust_keyword(&ident_str) {
                    TokenType::Keyword
                } else {
                    TokenType::Identifier
                };
                (ident_str, token_type)
            },
            TokenTree::Punct(punct) => {
                (punct.to_string(), TokenType::Operator)
            },
            TokenTree::Literal(literal) => {
                (literal.to_string(), TokenType::Literal)
            },
        };

        Ok(Token::new(content, token_type, line, column, Language::Rust))
    }

    /// Check if a string is a Rust keyword
    fn is_rust_keyword(&self, s: &str) -> bool {
        matches!(s,
            "as" | "break" | "const" | "continue" | "crate" | "else" | "enum" | "extern" |
            "false" | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop" | "match" |
            "mod" | "move" | "mut" | "pub" | "ref" | "return" | "self" | "Self" |
            "static" | "struct" | "super" | "trait" | "true" | "type" | "unsafe" |
            "use" | "where" | "while" | "async" | "await" | "dyn" | "abstract" |
            "become" | "box" | "do" | "final" | "macro" | "override" | "priv" |
            "typeof" | "unsized" | "virtual" | "yield" | "try"
        )
    }
}

impl LanguageParser for AstRustParser {
    fn supported_language(&self) -> Language {
        Language::Rust
    }

    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult> {
        let mut stats = ParseStats::new();

        // Parse the source into AST
        let file = self.parse_ast(source)?;

        // Extract semantic blocks based on configuration
        let blocks = self.extract_semantic_blocks(&file, &config)?;

        // Extract all tokens from AST
        let tokens = self.extract_tokens_from_ast(&file, source)?;

        // Update statistics
        stats.total_lines = source.lines().count();
        stats.blocks_created = blocks.len();
        stats.tokens_extracted = tokens.len();

        Ok(ParseResult {
            blocks,
            tokens,
            language: Language::Rust,
            stats,
        })
    }

    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<Token>> {
        // For AST parser, we don't tokenize individual lines
        // Instead, we parse the entire source and extract relevant tokens
        // This is a simplified implementation for compatibility

        // Try to parse the line as a simple statement or expression
        if let Ok(stmt) = syn::parse_str::<Stmt>(line) {
            let token_stream = stmt.to_token_stream();
            let mut tokens = Vec::new();

            for (i, token_tree) in token_stream.into_iter().enumerate() {
                let token = self.convert_token_tree_to_token(token_tree, line_number, i)?;
                tokens.push(token);
            }

            Ok(tokens)
        } else {
            // Fallback: create a single identifier token
            Ok(vec![Token::new(
                line.to_string(),
                TokenType::Identifier,
                line_number,
                0,
                Language::Rust,
            )])
        }
    }

    fn group_into_blocks(&self, tokens: Vec<Token>, config: &ParseConfig) -> Result<Vec<SemanticBlock>> {
        // For AST parser, grouping is done during AST traversal
        // This method is mainly for compatibility with the trait

        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        // Create a single block from all tokens
        let block = SemanticBlock::new(tokens, SemanticBlockType::Expression);
        Ok(vec![block])
    }
}

impl SyntaxHighlighter for AstRustParser {
    fn highlight_token(&self, token: &Token) -> HighlightStyle {
        use crate::parsers::traits::colors::*;

        match token.token_type {
            TokenType::Keyword => HighlightStyle::fg(BLUE).bold(),
            TokenType::Identifier => HighlightStyle::fg(WHITE),
            TokenType::Literal => HighlightStyle::fg(GREEN),
            TokenType::Operator => HighlightStyle::fg(YELLOW),
            TokenType::Comment => HighlightStyle::fg(BRIGHT_BLACK).italic(),
            TokenType::Function => HighlightStyle::fg(CYAN).bold(),
            TokenType::Type => HighlightStyle::fg(MAGENTA).bold(),
            _ => HighlightStyle::default(),
        }
    }
}

/// Visitor for extracting semantic blocks from AST
struct BlockExtractor<'a> {
    config: &'a ParseConfig,
    blocks: Vec<SemanticBlock>,
    current_line: usize,
}

impl<'a> BlockExtractor<'a> {
    fn new(config: &'a ParseConfig) -> Self {
        Self {
            config,
            blocks: Vec::new(),
            current_line: 1,
        }
    }

    /// Create a semantic block from an AST item
    fn create_block_from_ast_item(&mut self, item: &Item, block_type: SemanticBlockType) {
        // Convert AST item to tokens
        let token_stream = item.to_token_stream();
        let mut tokens = Vec::new();

        for (i, token_tree) in token_stream.into_iter().enumerate() {
            if let Ok(token) = self.convert_token_tree_to_token(token_tree, self.current_line, i) {
                tokens.push(token);
            }
        }

        if !tokens.is_empty() {
            let block = SemanticBlock::new(tokens, block_type);

            // Apply size constraints
            if block.char_count() >= self.config.min_block_size {
                if block.char_count() <= self.config.max_block_size {
                    self.blocks.push(block);
                } else {
                    // Split large blocks
                    let chunks = block.split_into_chunks(self.config.max_block_size);
                    self.blocks.extend(chunks);
                }
            }
        }
    }

    /// Create semantic blocks with advanced extraction for functions
    fn create_function_blocks(&mut self, item_fn: &syn::ItemFn, parser: &AstRustParser) {
        match self.config.block_granularity {
            BlockGranularity::Statement | BlockGranularity::Expression => {
                // Create separate blocks for signature and body
                if self.config.preserve_signatures {
                    if let Some(sig_block) = parser.extract_function_signature(item_fn) {
                        if sig_block.char_count() >= self.config.min_block_size {
                            self.blocks.push(sig_block);
                        }
                    }
                }

                // Extract generic constraints if present
                if let Some(constraints_block) = parser.extract_generic_constraints(&item_fn.sig.generics) {
                    if constraints_block.char_count() >= self.config.min_block_size {
                        self.blocks.push(constraints_block);
                    }
                }

                if let Some(body_block) = parser.extract_function_body(item_fn) {
                    if body_block.char_count() >= self.config.min_block_size {
                        if body_block.char_count() <= self.config.max_block_size {
                            self.blocks.push(body_block);
                        } else {
                            let chunks = body_block.split_into_chunks(self.config.max_block_size);
                            self.blocks.extend(chunks);
                        }
                    }
                }
            },
            BlockGranularity::Function | BlockGranularity::Module => {
                // Create complete function block
                let item = Item::Fn(item_fn.clone());
                self.create_block_from_ast_item(&item, SemanticBlockType::CompleteFunction);
            },
        }
    }

    /// Create semantic blocks with advanced extraction for impl blocks
    fn create_impl_blocks(&mut self, item_impl: &syn::ItemImpl, parser: &AstRustParser) {
        if self.config.semantic_grouping {
            // Create a complete impl block
            let item = Item::Impl(item_impl.clone());
            self.create_block_from_ast_item(&item, SemanticBlockType::ImplBlock);
        } else {
            // Extract individual methods
            let method_blocks = parser.extract_impl_methods(item_impl);
            for method_block in method_blocks {
                if method_block.char_count() >= self.config.min_block_size {
                    if method_block.char_count() <= self.config.max_block_size {
                        self.blocks.push(method_block);
                    } else {
                        let chunks = method_block.split_into_chunks(self.config.max_block_size);
                        self.blocks.extend(chunks);
                    }
                }
            }
        }
    }

    /// Create semantic blocks with advanced extraction for structs
    fn create_struct_blocks(&mut self, item_struct: &syn::ItemStruct, parser: &AstRustParser) {
        match self.config.block_granularity {
            BlockGranularity::Statement | BlockGranularity::Expression => {
                // Extract struct fields as separate block
                if let Some(fields_block) = parser.extract_struct_fields(item_struct) {
                    if fields_block.char_count() >= self.config.min_block_size {
                        self.blocks.push(fields_block);
                    }
                }

                // Extract generic constraints if present
                if let Some(constraints_block) = parser.extract_generic_constraints(&item_struct.generics) {
                    if constraints_block.char_count() >= self.config.min_block_size {
                        self.blocks.push(constraints_block);
                    }
                }

                // Also create the complete struct definition
                let item = Item::Struct(item_struct.clone());
                self.create_block_from_ast_item(&item, SemanticBlockType::TypeDefinition);
            },
            BlockGranularity::Function | BlockGranularity::Module => {
                // Create complete struct block
                let item = Item::Struct(item_struct.clone());
                self.create_block_from_ast_item(&item, SemanticBlockType::TypeDefinition);
            },
        }
    }

    /// Create semantic blocks with advanced extraction for enums
    fn create_enum_blocks(&mut self, item_enum: &syn::ItemEnum, parser: &AstRustParser) {
        match self.config.block_granularity {
            BlockGranularity::Statement | BlockGranularity::Expression => {
                // Extract enum variants as separate block
                if let Some(variants_block) = parser.extract_enum_variants(item_enum) {
                    if variants_block.char_count() >= self.config.min_block_size {
                        self.blocks.push(variants_block);
                    }
                }

                // Extract generic constraints if present
                if let Some(constraints_block) = parser.extract_generic_constraints(&item_enum.generics) {
                    if constraints_block.char_count() >= self.config.min_block_size {
                        self.blocks.push(constraints_block);
                    }
                }

                // Also create the complete enum definition
                let item = Item::Enum(item_enum.clone());
                self.create_block_from_ast_item(&item, SemanticBlockType::TypeDefinition);
            },
            BlockGranularity::Function | BlockGranularity::Module => {
                // Create complete enum block
                let item = Item::Enum(item_enum.clone());
                self.create_block_from_ast_item(&item, SemanticBlockType::TypeDefinition);
            },
        }
    }

    /// Convert token tree to our token type (helper method)
    fn convert_token_tree_to_token(&self, token_tree: TokenTree, line: usize, column: usize) -> Result<Token> {
        let (content, token_type) = match token_tree {
            TokenTree::Group(group) => {
                (group.to_string(), TokenType::Operator)
            },
            TokenTree::Ident(ident) => {
                let ident_str = ident.to_string();
                let token_type = if self.is_rust_keyword(&ident_str) {
                    TokenType::Keyword
                } else {
                    TokenType::Identifier
                };
                (ident_str, token_type)
            },
            TokenTree::Punct(punct) => {
                (punct.to_string(), TokenType::Operator)
            },
            TokenTree::Literal(literal) => {
                (literal.to_string(), TokenType::Literal)
            },
        };

        Ok(Token::new(content, token_type, line, column, Language::Rust))
    }

    fn is_rust_keyword(&self, s: &str) -> bool {
        matches!(s,
            "as" | "break" | "const" | "continue" | "crate" | "else" | "enum" | "extern" |
            "false" | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop" | "match" |
            "mod" | "move" | "mut" | "pub" | "ref" | "return" | "self" | "Self" |
            "static" | "struct" | "super" | "trait" | "true" | "type" | "unsafe" |
            "use" | "where" | "while" | "async" | "await" | "dyn"
        )
    }
}

impl<'a> Visit<'_> for BlockExtractor<'a> {
    fn visit_item(&mut self, item: &Item) {
        // Create a temporary parser for advanced extraction methods
        let parser = AstRustParser::new();

        match item {
            Item::Fn(item_fn) => {
                self.create_function_blocks(item_fn, &parser);
            },
            Item::Struct(item_struct) => {
                self.create_struct_blocks(item_struct, &parser);
            },
            Item::Enum(item_enum) => {
                self.create_enum_blocks(item_enum, &parser);
            },
            Item::Impl(item_impl) => {
                self.create_impl_blocks(item_impl, &parser);
            },
            Item::Use(_) => {
                if self.config.include_imports {
                    self.create_block_from_ast_item(item, SemanticBlockType::ImportGroup);
                }
            },
            Item::Mod(_) => {
                self.create_block_from_ast_item(item, SemanticBlockType::Module);
            },
            Item::Const(_) | Item::Static(_) => {
                self.create_block_from_ast_item(item, SemanticBlockType::DeclarationGroup);
            },
            Item::Trait(_) => {
                self.create_block_from_ast_item(item, SemanticBlockType::TypeDefinition);
            },
            _ => {
                // Handle other item types as expressions
                self.create_block_from_ast_item(item, SemanticBlockType::Expression);
            },
        }

        // Continue visiting nested items
        syn::visit::visit_item(self, item);
    }
}

/// Visitor for extracting tokens from AST
struct TokenExtractor {
    tokens: Vec<Token>,
    source: String,
    current_line: usize,
    current_column: usize,
}

impl TokenExtractor {
    fn new(source: &str) -> Self {
        Self {
            tokens: Vec::new(),
            source: source.to_string(),
            current_line: 1,
            current_column: 0,
        }
    }
}

impl<'ast> Visit<'ast> for TokenExtractor {
    fn visit_item(&mut self, item: &'ast Item) {
        // Extract tokens from each item
        let token_stream = item.to_token_stream();

        for token_tree in token_stream {
            if let Ok(token) = self.convert_token_tree_to_token(token_tree) {
                self.tokens.push(token);
            }
        }

        // Continue visiting
        syn::visit::visit_item(self, item);
    }

}

impl TokenExtractor {
    fn convert_token_tree_to_token(&mut self, token_tree: TokenTree) -> Result<Token> {
        let (content, token_type) = match token_tree {
            TokenTree::Group(group) => {
                (group.to_string(), TokenType::Operator)
            },
            TokenTree::Ident(ident) => {
                let ident_str = ident.to_string();
                let token_type = if self.is_rust_keyword(&ident_str) {
                    TokenType::Keyword
                } else {
                    TokenType::Identifier
                };
                (ident_str, token_type)
            },
            TokenTree::Punct(punct) => {
                (punct.to_string(), TokenType::Operator)
            },
            TokenTree::Literal(literal) => {
                (literal.to_string(), TokenType::Literal)
            },
        };

        // Update position tracking
        self.current_column += content.len();

        Ok(Token::new(
            content,
            token_type,
            self.current_line,
            self.current_column,
            Language::Rust,
        ))
    }

    fn is_rust_keyword(&self, s: &str) -> bool {
        matches!(s,
            "as" | "break" | "const" | "continue" | "crate" | "else" | "enum" | "extern" |
            "false" | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop" | "match" |
            "mod" | "move" | "mut" | "pub" | "ref" | "return" | "self" | "Self" |
            "static" | "struct" | "super" | "trait" | "true" | "type" | "unsafe" |
            "use" | "where" | "while" | "async" | "await" | "dyn"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ast_parser_creation() {
        let parser = AstRustParser::new();
        assert_eq!(parser.supported_language(), Language::Rust);
    }

    #[test]
    fn test_simple_function_parsing() {
        let parser = AstRustParser::new();
        let source = r#"
fn main() {
    println!("Hello, world!");
}
"#;

        let config = ParseConfig::new();
        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());
        assert_eq!(parse_result.language, Language::Rust);
    }

    #[test]
    fn test_function_signature_extraction() {
        let parser = AstRustParser::new();
        let source = r#"
pub fn calculate(x: i32, y: i32) -> i32 {
    x + y
}
"#;

        let config = ParseConfig::new()
            .with_preserve_signatures(true)
            .with_granularity(BlockGranularity::Statement);

        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());

        // Should have separate signature and body blocks
        let signature_blocks: Vec<_> = parse_result.blocks.iter()
            .filter(|b| b.block_type == SemanticBlockType::FunctionSignature)
            .collect();
        assert!(!signature_blocks.is_empty());
    }

    #[test]
    fn test_struct_parsing() {
        let parser = AstRustParser::new();
        let source = r#"
struct User {
    name: String,
    email: String,
    age: u32,
}
"#;

        let config = ParseConfig::new()
            .with_granularity(BlockGranularity::Expression);

        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());
    }

    #[test]
    fn test_impl_block_parsing() {
        let parser = AstRustParser::new();
        let source = r#"
impl User {
    fn new(name: String, email: String) -> Self {
        Self { name, email, age: 0 }
    }

    fn get_name(&self) -> &str {
        &self.name
    }
}
"#;

        let config = ParseConfig::new()
            .with_semantic_grouping(false); // Extract individual methods

        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());
    }

    #[test]
    fn test_generic_constraints_extraction() {
        let parser = AstRustParser::new();
        let source = r#"
struct Container<T>
where
    T: Clone + Send + Sync,
{
    data: T,
}
"#;

        let config = ParseConfig::new()
            .with_granularity(BlockGranularity::Expression);

        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());

        // Should have generic constraints block
        let constraint_blocks: Vec<_> = parse_result.blocks.iter()
            .filter(|b| b.block_type == SemanticBlockType::GenericConstraints)
            .collect();
        assert!(!constraint_blocks.is_empty());
    }

    #[test]
    fn test_complex_function_with_generics() {
        let parser = AstRustParser::new();
        let source = r#"
pub fn process_items<T, U>(items: Vec<T>) -> Result<Vec<U>, ProcessingError>
where
    T: Clone + Send,
    U: From<T> + Default,
{
    let mut results = Vec::new();
    for item in items {
        let processed = U::from(item);
        results.push(processed);
    }
    Ok(results)
}
"#;

        let config = ParseConfig::new()
            .with_preserve_signatures(true)
            .with_granularity(BlockGranularity::Statement);

        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());

        // Should have some blocks from the complex function
        assert!(!parse_result.blocks.is_empty());

        // Check that we have at least one of the expected block types
        let has_signature = parse_result.blocks.iter()
            .any(|b| b.block_type == SemanticBlockType::FunctionSignature);
        let has_constraints = parse_result.blocks.iter()
            .any(|b| b.block_type == SemanticBlockType::GenericConstraints);
        let has_body = parse_result.blocks.iter()
            .any(|b| b.block_type == SemanticBlockType::FunctionBody);

        // At least one should be present
        assert!(has_signature || has_constraints || has_body);
    }

    #[test]
    fn test_keyword_detection() {
        let parser = AstRustParser::new();
        assert!(parser.is_rust_keyword("fn"));
        assert!(parser.is_rust_keyword("let"));
        assert!(parser.is_rust_keyword("mut"));
        assert!(!parser.is_rust_keyword("main"));
        assert!(!parser.is_rust_keyword("variable"));
    }

    #[test]
    fn test_tokenize_simple_line() {
        let parser = AstRustParser::new();
        let line = "let x = 42;";
        let result = parser.tokenize_line(line, 1);

        assert!(result.is_ok());
        let tokens = result.unwrap();
        assert!(!tokens.is_empty());
    }
}
