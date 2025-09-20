//! AST-based Rust parser that extracts natural source code blocks

use crate::core::{Language, SemanticBlock, SemanticBlockType, Token, TokenType};
use crate::parsers::traits::{LanguageParser, ParseConfig, ParseResult, ParseStats, SyntaxHighlighter, HighlightStyle, BlockGranularity};
use crate::Result;
use syn::{File, Item, Stmt, Expr, ItemFn, ItemStruct, ItemEnum, ItemImpl, ImplItem};
use syn::visit::Visit;
use quote::ToTokens;


/// AST-based Rust parser that provides semantic understanding of code structure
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

    /// Extract blocks using comprehensive AST-based analysis
    fn extract_ast_blocks(&self, source: &str, config: &ParseConfig) -> Result<Vec<SemanticBlock>> {
        // Parse the source into AST
        let syntax_tree = syn::parse_file(source)?;

        // Use AST visitor to extract semantic blocks
        let mut extractor = AstBlockExtractor::new(source, config.clone());
        extractor.visit_file(&syntax_tree);

        // If we didn't get enough blocks, fall back to item-level extraction
        if extractor.blocks.len() < 3 {
            let mut item_extractor = ItemExtractor::new(source, config.clone());
            item_extractor.visit_file(&syntax_tree);

            // If item extractor produced more blocks, use those instead
            if item_extractor.blocks.len() > extractor.blocks.len() {
                return Ok(item_extractor.blocks);
            }
        }

        Ok(extractor.blocks)
    }


    /// Parse source code into a syn AST
    fn parse_ast(&self, source: &str) -> Result<File> {
        syn::parse_file(source)
            .map_err(|e| crate::Error::Parse(format!("AST parsing failed: {}", e)))
    }

    /// Extract natural source code for a span from the original source
    fn extract_source_text(&self, source: &str, start_line: usize, end_line: usize) -> String {
        let lines: Vec<&str> = source.lines().collect();

        if start_line == 0 || end_line == 0 || start_line > lines.len() || end_line > lines.len() {
            return String::new();
        }

        let start_idx = start_line.saturating_sub(1);
        let end_idx = end_line.min(lines.len());

        lines[start_idx..end_idx].join("\n")
    }

    /// Get approximate line range for an AST item by analyzing the source
    fn get_item_line_range(&self, item: &Item, source: &str) -> (usize, usize) {
        let source_text = item.to_token_stream().to_string();
        let item_first_line = match item {
            Item::Fn(item_fn) => {
                // Look for function name in source to find approximate location
                self.find_item_in_source(source, &item_fn.sig.ident.to_string(), "fn")
            },
            Item::Struct(item_struct) => {
                self.find_item_in_source(source, &item_struct.ident.to_string(), "struct")
            },
            Item::Enum(item_enum) => {
                self.find_item_in_source(source, &item_enum.ident.to_string(), "enum")
            },
            Item::Impl(item_impl) => {
                if let syn::Type::Path(path) = &*item_impl.self_ty {
                    if let Some(ident) = path.path.segments.last() {
                        self.find_item_in_source(source, &ident.ident.to_string(), "impl")
                    } else {
                        1
                    }
                } else {
                    1
                }
            },
            Item::Use(item_use) => {
                self.find_item_in_source(source, &item_use.tree.to_token_stream().to_string(), "use")
            },
            _ => 1,
        };

        // Estimate end line based on content (simple heuristic)
        let estimated_lines = source_text.lines().count().max(1);
        (item_first_line, item_first_line + estimated_lines - 1)
    }

    /// Find an item in source by looking for keyword + identifier pattern
    fn find_item_in_source(&self, source: &str, identifier: &str, keyword: &str) -> usize {
        for (line_num, line) in source.lines().enumerate() {
            if line.contains(keyword) && line.contains(identifier) {
                return line_num + 1;
            }
        }
        1
    }

    /// Extract semantic blocks from the AST using original source code
    fn extract_semantic_blocks(&self, file: &File, source: &str, config: &ParseConfig) -> Result<Vec<SemanticBlock>> {
        let mut blocks = Vec::new();

        for item in &file.items {
            let item_blocks = self.extract_blocks_from_item(item, source, config);
            blocks.extend(item_blocks);
        }

        Ok(blocks)
    }

    /// Extract blocks from a single AST item
    fn extract_blocks_from_item(&self, item: &Item, source: &str, config: &ParseConfig) -> Vec<SemanticBlock> {
        let mut blocks = Vec::new();

        match item {
            Item::Fn(item_fn) => {
                blocks.extend(self.extract_function_blocks(item_fn, source, config));
            },
            Item::Struct(item_struct) => {
                let block = self.extract_struct_block(item_struct, source);
                if let Some(block) = block {
                    blocks.push(block);
                }
            },
            Item::Enum(item_enum) => {
                let block = self.extract_enum_block(item_enum, source);
                if let Some(block) = block {
                    blocks.push(block);
                }
            },
            Item::Impl(item_impl) => {
                blocks.extend(self.extract_impl_blocks(item_impl, source, config));
            },
            Item::Use(_) => {
                if config.include_imports {
                    let block = self.extract_generic_block(item, source);
                    if let Some(block) = block {
                        blocks.push(block);
                    }
                }
            },
            _ => {
                // Handle other items as generic blocks
                let block = self.extract_generic_block(item, source);
                if let Some(block) = block {
                    blocks.push(block);
                }
            }
        }

        blocks
    }

    /// Extract function-related blocks with proper granularity
    fn extract_function_blocks(&self, item_fn: &syn::ItemFn, source: &str, config: &ParseConfig) -> Vec<SemanticBlock> {
        let mut blocks = Vec::new();
        let func_name = &item_fn.sig.ident.to_string();

        // Find function in source
        let func_lines = self.find_function_lines(source, func_name);
        if func_lines.is_empty() {
            return blocks;
        }

        match config.block_granularity {
            BlockGranularity::Statement | BlockGranularity::Expression => {
                // Extract signature and body separately
                if config.preserve_signatures {
                    if let Some(sig_block) = self.extract_function_signature(source, &func_lines) {
                        blocks.push(sig_block);
                    }
                }

                // Extract function body in manageable chunks
                let body_blocks = self.extract_function_body_chunks(source, &func_lines, config.max_block_size);
                blocks.extend(body_blocks);
            },
            BlockGranularity::Function | BlockGranularity::Module => {
                // Extract complete function, possibly chunked if too large
                let complete_func = self.extract_complete_function(source, &func_lines, config.max_block_size);
                blocks.extend(complete_func);
            },
        }

        blocks
    }

    /// Find all lines that belong to a function
    fn find_function_lines(&self, source: &str, func_name: &str) -> Vec<String> {
        let lines: Vec<&str> = source.lines().collect();
        let mut func_lines = Vec::new();
        let mut in_function = false;
        let mut brace_count = 0;

        for line in lines {
            if !in_function && line.contains("fn") && line.contains(func_name) {
                in_function = true;
                func_lines.push(line.to_string());

                // Count braces in the signature line
                for ch in line.chars() {
                    match ch {
                        '{' => brace_count += 1,
                        '}' => brace_count -= 1,
                        _ => {}
                    }
                }
                continue;
            }

            if in_function {
                func_lines.push(line.to_string());

                // Count braces to find function end
                for ch in line.chars() {
                    match ch {
                        '{' => brace_count += 1,
                        '}' => {
                            brace_count -= 1;
                            if brace_count == 0 {
                                in_function = false;
                                return func_lines;
                            }
                        },
                        _ => {}
                    }
                }
            }
        }

        func_lines
    }

    /// Extract function signature as a block
    fn extract_function_signature(&self, source: &str, func_lines: &[String]) -> Option<SemanticBlock> {
        if func_lines.is_empty() {
            return None;
        }

        // Find signature lines (everything before opening brace)
        let mut sig_lines = Vec::new();

        for line in func_lines {
            sig_lines.push(line.clone());
            if line.contains('{') {
                // Remove the opening brace and everything after
                if let Some(brace_pos) = line.find('{') {
                    let without_brace = &line[..brace_pos];
                    sig_lines.pop(); // Remove the line with brace
                    sig_lines.push(without_brace.to_string());
                }
                break;
            }
        }

        if sig_lines.is_empty() {
            return None;
        }

        let signature_text = sig_lines.join("\n");
        if signature_text.is_empty() {
            return None;
        }

        let token = Token::new(
            signature_text,
            TokenType::Function,
            1,
            0,
            Language::Rust,
        );

        Some(SemanticBlock::new(vec![token], SemanticBlockType::FunctionSignature))
    }

    /// Extract function body in manageable chunks
    fn extract_function_body_chunks(&self, source: &str, func_lines: &[String], max_size: usize) -> Vec<SemanticBlock> {
        let mut blocks = Vec::new();

        // Find body lines (everything after opening brace, before closing brace)
        let mut body_lines = Vec::new();
        let mut found_opening = false;

        for line in func_lines {
            if found_opening {
                // Check if this line contains the final closing brace
                let closing_brace_count = line.chars().filter(|&c| c == '}').count();
                let opening_brace_count = line.chars().filter(|&c| c == '{').count();

                if closing_brace_count > opening_brace_count && line.trim() == "}" {
                    // This is likely the final closing brace
                    break;
                }
                body_lines.push(line.clone());
            } else if line.contains('{') {
                found_opening = true;
                // Add any content after the opening brace on the same line
                if let Some(brace_pos) = line.find('{') {
                    let after_brace = &line[brace_pos + 1..];
                    if !after_brace.trim().is_empty() {
                        body_lines.push(after_brace.to_string());
                    }
                }
            }
        }

        if body_lines.is_empty() {
            return blocks;
        }

        // Split body into logical chunks
        let chunks = self.split_into_logical_chunks(&body_lines, max_size);

        for chunk in chunks {
            let token = Token::new(
                chunk,
                TokenType::Function,
                1,
                0,
                Language::Rust,
            );
            blocks.push(SemanticBlock::new(vec![token], SemanticBlockType::FunctionBody));
        }

        blocks
    }

    /// Extract complete function, possibly in chunks
    fn extract_complete_function(&self, source: &str, func_lines: &[String], max_size: usize) -> Vec<SemanticBlock> {
        let mut blocks = Vec::new();
        let complete_text = func_lines.join("\n");

        if complete_text.len() <= max_size {
            let token = Token::new(
                complete_text,
                TokenType::Function,
                1,
                0,
                Language::Rust,
            );
            blocks.push(SemanticBlock::new(vec![token], SemanticBlockType::CompleteFunction));
        } else {
            // Split large function into chunks
            let chunks = self.split_into_logical_chunks(func_lines, max_size);
            for chunk in chunks {
                let token = Token::new(
                    chunk,
                    TokenType::Function,
                    1,
                    0,
                    Language::Rust,
                );
                blocks.push(SemanticBlock::new(vec![token], SemanticBlockType::CompleteFunction));
            }
        }

        blocks
    }

    /// Split lines into logical chunks respecting code structure - NEVER break if-else chains
    fn split_into_logical_chunks(&self, lines: &[String], max_size: usize) -> Vec<String> {
        let mut chunks = Vec::new();
        let mut current_chunk = Vec::new();
        let mut current_size = 0;

        for (i, line) in lines.iter().enumerate() {
            let line_size = line.len() + 1; // +1 for newline

            // If adding this line would exceed max_size, finalize current chunk
            if current_size + line_size > max_size && !current_chunk.is_empty() {
                chunks.push(current_chunk.join("\n"));
                current_chunk.clear();
                current_size = 0;
            }

            current_chunk.push(line.clone());
            current_size += line_size;

            let trimmed = line.trim();

            // Check if we can safely break after this line
            let mut can_break = false;

            // Safe to break after complete statements
            if trimmed.is_empty() || trimmed.ends_with(';') || trimmed.ends_with('}') {
                // But NEVER break if-else chains
                if i + 1 < lines.len() {
                    let next_line = lines[i + 1].trim();
                    if !next_line.starts_with("else") {
                        can_break = true;
                    }
                } else {
                    can_break = true;
                }
            }

            // Break at natural complete boundaries if chunk is reasonably sized
            if can_break && current_size >= max_size / 2 {
                chunks.push(current_chunk.join("\n"));
                current_chunk.clear();
                current_size = 0;
            }
        }

        if !current_chunk.is_empty() {
            chunks.push(current_chunk.join("\n"));
        }

        chunks
    }

    /// Extract struct block from source
    fn extract_struct_block(&self, item_struct: &syn::ItemStruct, source: &str) -> Option<SemanticBlock> {
        let struct_name = &item_struct.ident.to_string();
        let struct_lines = self.find_item_block(source, struct_name, "struct");

        if struct_lines.is_empty() {
            return None;
        }

        let struct_text = struct_lines.join("\n");
        let token = Token::new(
            struct_text,
            TokenType::Type,
            1,
            0,
            Language::Rust,
        );

        Some(SemanticBlock::new(vec![token], SemanticBlockType::TypeDefinition))
    }

    /// Extract enum block from source
    fn extract_enum_block(&self, item_enum: &syn::ItemEnum, source: &str) -> Option<SemanticBlock> {
        let enum_name = &item_enum.ident.to_string();
        let enum_lines = self.find_item_block(source, enum_name, "enum");

        if enum_lines.is_empty() {
            return None;
        }

        let enum_text = enum_lines.join("\n");
        let token = Token::new(
            enum_text,
            TokenType::Type,
            1,
            0,
            Language::Rust,
        );

        Some(SemanticBlock::new(vec![token], SemanticBlockType::TypeDefinition))
    }

    /// Extract impl blocks
    fn extract_impl_blocks(&self, item_impl: &syn::ItemImpl, source: &str, config: &ParseConfig) -> Vec<SemanticBlock> {
        let mut blocks = Vec::new();

        // Find impl block in source
        let impl_keyword = if let syn::Type::Path(path) = &*item_impl.self_ty {
            if let Some(ident) = path.path.segments.last() {
                format!("impl {}", ident.ident)
            } else {
                "impl".to_string()
            }
        } else {
            "impl".to_string()
        };

        let impl_lines = self.find_item_block(source, &impl_keyword, "impl");

        if config.semantic_grouping {
            // Return complete impl block
            let impl_text = impl_lines.join("\n");
            let token = Token::new(
                impl_text,
                TokenType::Type,
                1,
                0,
                Language::Rust,
            );
            blocks.push(SemanticBlock::new(vec![token], SemanticBlockType::ImplBlock));
        } else {
            // Extract individual methods from impl block
            let method_blocks = self.extract_methods_from_impl(&impl_lines, config.max_block_size);
            blocks.extend(method_blocks);
        }

        blocks
    }

    /// Extract individual methods from impl block lines
    fn extract_methods_from_impl(&self, impl_lines: &[String], max_size: usize) -> Vec<SemanticBlock> {
        let mut blocks = Vec::new();
        let mut current_method = Vec::new();
        let mut in_method = false;
        let mut brace_count = 0;

        for line in impl_lines {
            if line.trim().starts_with("fn ") || line.contains(" fn ") {
                if !current_method.is_empty() {
                    // Finish previous method
                    let method_text = current_method.join("\n");
                    if method_text.len() <= max_size {
                        let token = Token::new(
                            method_text,
                            TokenType::Function,
                            1,
                            0,
                            Language::Rust,
                        );
                        blocks.push(SemanticBlock::new(vec![token], SemanticBlockType::MethodDefinition));
                    }
                }

                current_method.clear();
                in_method = true;
                brace_count = 0;
            }

            if in_method {
                current_method.push(line.clone());

                for ch in line.chars() {
                    match ch {
                        '{' => brace_count += 1,
                        '}' => {
                            brace_count -= 1;
                            if brace_count == 0 {
                                in_method = false;
                                break;
                            }
                        },
                        _ => {}
                    }
                }
            }
        }

        // Handle final method
        if !current_method.is_empty() {
            let method_text = current_method.join("\n");
            if method_text.len() <= max_size {
                let token = Token::new(
                    method_text,
                    TokenType::Function,
                    1,
                    0,
                    Language::Rust,
                );
                blocks.push(SemanticBlock::new(vec![token], SemanticBlockType::MethodDefinition));
            }
        }

        blocks
    }

    /// Find a complete item block (struct, enum, impl) in source
    fn find_item_block(&self, source: &str, identifier: &str, keyword: &str) -> Vec<String> {
        let lines: Vec<&str> = source.lines().collect();
        let mut item_lines = Vec::new();
        let mut in_item = false;
        let mut brace_count = 0;

        for line in lines {
            if !in_item && line.contains(keyword) && line.contains(identifier) {
                in_item = true;
                item_lines.push(line.to_string());

                for ch in line.chars() {
                    match ch {
                        '{' => brace_count += 1,
                        '}' => brace_count -= 1,
                        _ => {}
                    }
                }
                continue;
            }

            if in_item {
                item_lines.push(line.to_string());

                for ch in line.chars() {
                    match ch {
                        '{' => brace_count += 1,
                        '}' => {
                            brace_count -= 1;
                            if brace_count == 0 {
                                return item_lines;
                            }
                        },
                        _ => {}
                    }
                }
            }
        }

        item_lines
    }

    /// Extract use block from source
    fn extract_use_block(&self, item: &Item, source: &str) -> Option<SemanticBlock> {
        // For use statements, just extract the single line
        if let Item::Use(use_item) = item {
            let use_text = format!("use {};", use_item.tree.to_token_stream());
            let token = Token::new(
                use_text,
                TokenType::Import,
                1,
                0,
                Language::Rust,
            );
            return Some(SemanticBlock::new(vec![token], SemanticBlockType::ImportGroup));
        }
        None
    }

    /// Extract generic block for other item types
    fn extract_generic_block(&self, item: &Item, source: &str) -> Option<SemanticBlock> {
        let item_text = item.to_token_stream().to_string();
        let token = Token::new(
            item_text,
            TokenType::Identifier,
            1,
            0,
            Language::Rust,
        );

        Some(SemanticBlock::new(vec![token], SemanticBlockType::Expression))
    }
}

/// AST visitor that extracts complete semantic blocks using proper AST traversal
struct AstBlockExtractor {
    source: String,
    config: ParseConfig,
    blocks: Vec<SemanticBlock>,
    source_lines: Vec<String>,
}

impl AstBlockExtractor {
    fn new(source: &str, config: ParseConfig) -> Self {
        Self {
            source: source.to_string(),
            config,
            blocks: Vec::new(),
            source_lines: source.lines().map(|s| s.to_string()).collect(),
        }
    }

    /// Extract source text for a syntax node preserving original formatting
    fn extract_node_source(&self, node: &dyn ToTokens) -> String {
        // Get the formatted version to extract key identifiers
        let formatted = quote::ToTokens::to_token_stream(node).to_string();

        // Try to find the original source by matching semantic patterns
        if let Some(original) = self.find_original_by_pattern(&formatted) {
            original
        } else {
            // Fallback: return formatted but improve readability
            formatted
                .replace(" { ", " {\n\t")
                .replace(" ; ", ";\n\t")
                .replace(" } ", "\n}")
        }
    }

    /// Find original source by semantic pattern matching
    fn find_original_by_pattern(&self, formatted: &str) -> Option<String> {
        // Extract function/struct/enum name and keywords
        let tokens: Vec<&str> = formatted.split_whitespace().collect();
        if tokens.len() < 2 {
            return None;
        }

        let keyword = tokens[0]; // "fn", "struct", "enum", "impl", etc.
        let identifier = if tokens.len() > 1 { tokens[1] } else { return None; };

        // Search for the construct in original source lines
        for (start_line, line) in self.source_lines.iter().enumerate() {
            if line.contains(keyword) && line.contains(identifier) {
                return self.extract_complete_construct_from_line(start_line);
            }
        }

        None
    }

    /// Extract complete construct starting from a specific line
    fn extract_complete_construct_from_line(&self, start_line: usize) -> Option<String> {
        if start_line >= self.source_lines.len() {
            return None;
        }

        let mut lines = Vec::new();
        let mut brace_depth = 0;
        let mut paren_depth = 0;
        let mut found_opening_brace = false;

        for i in start_line..self.source_lines.len() {
            let line = &self.source_lines[i];
            lines.push(line.clone());

            // Track nesting depth to find complete constructs
            for ch in line.chars() {
                match ch {
                    '{' => {
                        brace_depth += 1;
                        found_opening_brace = true;
                    },
                    '}' => {
                        brace_depth -= 1;
                    },
                    '(' => paren_depth += 1,
                    ')' => paren_depth -= 1,
                    _ => {}
                }
            }

            // Check if we've completed a construct
            if found_opening_brace && brace_depth == 0 {
                return Some(lines.join("\n"));
            }

            // For single-line constructs (like simple expressions)
            if !found_opening_brace && (line.ends_with(';') || line.ends_with(',')) && paren_depth == 0 {
                return Some(lines.join("\n"));
            }

            // Safety: don't extract more than 100 lines
            if lines.len() > 100 {
                break;
            }
        }

        // Return what we have if we didn't find a clean boundary
        if !lines.is_empty() {
            Some(lines.join("\n"))
        } else {
            None
        }
    }

    /// Create a semantic block from a syntax node
    fn create_block(&mut self, source: String, token_type: TokenType, block_type: SemanticBlockType) {
        if source.trim().is_empty() || source.len() > self.config.max_block_size {
            return;
        }

        // Normalize indentation by removing common leading whitespace
        let normalized_source = self.normalize_indentation(&source);

        let token = Token::new(
            normalized_source,
            token_type,
            1,
            0,
            Language::Rust,
        );

        self.blocks.push(SemanticBlock::new(vec![token], block_type));
    }

    /// Remove common leading whitespace/tabs from all lines
    fn normalize_indentation(&self, source: &str) -> String {
        let lines: Vec<&str> = source.lines().collect();
        if lines.is_empty() {
            return source.to_string();
        }

        // Find the minimum indentation (common leading whitespace)
        let min_indent = lines
            .iter()
            .filter(|line| !line.trim().is_empty()) // Ignore empty lines
            .map(|line| {
                line.chars()
                    .take_while(|ch| *ch == ' ' || *ch == '\t')
                    .count()
            })
            .min()
            .unwrap_or(0);

        if min_indent == 0 {
            return source.to_string();
        }

        // Remove the common indentation from all lines
        let normalized_lines: Vec<String> = lines
            .iter()
            .map(|line| {
                if line.trim().is_empty() {
                    // Keep empty lines as-is
                    line.to_string()
                } else {
                    // Remove the common leading whitespace
                    line.chars().skip(min_indent).collect()
                }
            })
            .collect();

        normalized_lines.join("\n")
    }
}

impl<'ast> Visit<'ast> for AstBlockExtractor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        match self.config.block_granularity {
            BlockGranularity::Module | BlockGranularity::Function => {
                // Extract complete function as one block
                let source = self.extract_node_source(node);
                self.create_block(source, TokenType::Function, SemanticBlockType::CompleteFunction);
            },
            BlockGranularity::Statement | BlockGranularity::Expression => {
                // Extract signature separately if requested
                if self.config.preserve_signatures {
                    let sig_source = format!("{} {}",
                        quote::ToTokens::to_token_stream(&node.vis).to_string(),
                        quote::ToTokens::to_token_stream(&node.sig).to_string()
                    );
                    self.create_block(sig_source, TokenType::Function, SemanticBlockType::FunctionSignature);
                }

                // Extract function body statements
                self.visit_block(&node.block);
            }
        }
    }

    fn visit_stmt(&mut self, node: &'ast Stmt) {
        let source = self.extract_node_source(node);

        // Only create blocks for meaningful statements
        match node {
            Stmt::Local(_) => {
                // Variable declarations
                self.create_block(source, TokenType::Declaration, SemanticBlockType::DeclarationGroup);
            },
            Stmt::Item(_) => {
                // Nested items (functions, structs, etc.)
                syn::visit::visit_stmt(self, node);
            },
            Stmt::Expr(expr, _) => {
                // Expression statements - handle control flow specially
                match expr {
                    Expr::If(_) | Expr::Match(_) | Expr::Loop(_) | Expr::ForLoop(_) | Expr::While(_) => {
                        self.create_block(source, TokenType::Control, SemanticBlockType::ControlFlow);
                        // Don't visit children - we want the complete construct
                        return;
                    },
                    _ => {
                        self.create_block(source, TokenType::Identifier, SemanticBlockType::Expression);
                    }
                }
            },
            Stmt::Macro(_) => {
                // Macro statements
                self.create_block(source, TokenType::Keyword, SemanticBlockType::Expression);
            }
        }
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        let source = self.extract_node_source(node);
        self.create_block(source, TokenType::Type, SemanticBlockType::TypeDefinition);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        let source = self.extract_node_source(node);
        self.create_block(source, TokenType::Type, SemanticBlockType::TypeDefinition);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        match self.config.block_granularity {
            BlockGranularity::Module => {
                // Extract complete impl block
                let source = self.extract_node_source(node);
                self.create_block(source, TokenType::Type, SemanticBlockType::ImplBlock);
            },
            _ => {
                // Extract individual methods
                for item in &node.items {
                    if let ImplItem::Fn(method) = item {
                        let method_source = self.extract_node_source(method);
                        self.create_block(method_source, TokenType::Function, SemanticBlockType::MethodDefinition);
                    }
                }
            }
        }
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        if self.config.include_imports {
            let source = self.extract_node_source(node);
            self.create_block(source, TokenType::Import, SemanticBlockType::ImportGroup);
        }
    }
}

/// Fallback visitor that extracts items when AST visitor produces too few blocks
struct ItemExtractor {
    source: String,
    config: ParseConfig,
    blocks: Vec<SemanticBlock>,
}

impl ItemExtractor {
    fn new(source: &str, config: ParseConfig) -> Self {
        Self {
            source: source.to_string(),
            config,
            blocks: Vec::new(),
        }
    }

    fn extract_node_source(&self, node: &dyn ToTokens) -> String {
        // For ItemExtractor, we'll use formatted output with basic formatting
        let formatted = quote::ToTokens::to_token_stream(node).to_string();

        // Apply basic formatting to make it more readable while preserving structure
        formatted
            .replace(" { ", " {\n\t")
            .replace(" ; ", ";\n\t")
            .replace(" } ", "\n}")
            .replace("{ ", "{\n\t")
            .replace("; ", ";\n\t")
    }

    fn create_block(&mut self, source: String, token_type: TokenType, block_type: SemanticBlockType) {
        if source.trim().is_empty() {
            return;
        }

        // Normalize indentation by removing common leading whitespace
        let normalized_source = self.normalize_indentation(&source);

        // Split large blocks while preserving semantic boundaries
        if normalized_source.len() > self.config.max_block_size {
            self.split_large_block(normalized_source, token_type, block_type);
            return;
        }

        let token = Token::new(normalized_source, token_type, 1, 0, Language::Rust);
        self.blocks.push(SemanticBlock::new(vec![token], block_type));
    }

    fn split_large_block(&mut self, source: String, token_type: TokenType, block_type: SemanticBlockType) {
        let lines: Vec<&str> = source.lines().collect();
        let mut current_chunk = Vec::new();
        let mut current_size = 0;

        for line in lines {
            let line_size = line.len() + 1;

            if current_size + line_size > self.config.max_block_size && !current_chunk.is_empty() {
                let chunk_source = current_chunk.join("\n");
                let token = Token::new(chunk_source, token_type, 1, 0, Language::Rust);
                self.blocks.push(SemanticBlock::new(vec![token], block_type));

                current_chunk.clear();
                current_size = 0;
            }

            current_chunk.push(line);
            current_size += line_size;
        }

        if !current_chunk.is_empty() {
            let chunk_source = current_chunk.join("\n");
            let token = Token::new(chunk_source, token_type, 1, 0, Language::Rust);
            self.blocks.push(SemanticBlock::new(vec![token], block_type));
        }
    }

    /// Remove common leading whitespace/tabs from all lines
    fn normalize_indentation(&self, source: &str) -> String {
        let lines: Vec<&str> = source.lines().collect();
        if lines.is_empty() {
            return source.to_string();
        }

        // Find the minimum indentation (common leading whitespace)
        let min_indent = lines
            .iter()
            .filter(|line| !line.trim().is_empty()) // Ignore empty lines
            .map(|line| {
                line.chars()
                    .take_while(|ch| *ch == ' ' || *ch == '\t')
                    .count()
            })
            .min()
            .unwrap_or(0);

        if min_indent == 0 {
            return source.to_string();
        }

        // Remove the common indentation from all lines
        let normalized_lines: Vec<String> = lines
            .iter()
            .map(|line| {
                if line.trim().is_empty() {
                    // Keep empty lines as-is
                    line.to_string()
                } else {
                    // Remove the common leading whitespace
                    line.chars().skip(min_indent).collect()
                }
            })
            .collect();

        normalized_lines.join("\n")
    }
}

impl<'ast> Visit<'ast> for ItemExtractor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let source = self.extract_node_source(node);
        self.create_block(source, TokenType::Function, SemanticBlockType::CompleteFunction);
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        let source = self.extract_node_source(node);
        self.create_block(source, TokenType::Type, SemanticBlockType::TypeDefinition);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        let source = self.extract_node_source(node);
        self.create_block(source, TokenType::Type, SemanticBlockType::TypeDefinition);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let source = self.extract_node_source(node);
        self.create_block(source, TokenType::Type, SemanticBlockType::ImplBlock);
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        if self.config.include_imports {
            let source = self.extract_node_source(node);
            self.create_block(source, TokenType::Import, SemanticBlockType::ImportGroup);
        }
    }
}

impl LanguageParser for AstRustParser {
    fn supported_language(&self) -> Language {
        Language::Rust
    }

    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult> {
        let mut stats = ParseStats::new();

        // Use comprehensive AST-based block extraction
        let blocks = self.extract_ast_blocks(source, &config)?;

        // For token extraction, we'll create simple tokens from the blocks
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
        // For single line tokenization, create a simple token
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
        // For AST parser, grouping is done during AST traversal
        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        let block = SemanticBlock::new(tokens, SemanticBlockType::Expression);
        Ok(vec![block])
    }
}

impl SyntaxHighlighter for AstRustParser {
    fn highlight_token(&self, token: &Token) -> HighlightStyle {
        use crate::parsers::traits::colors::*;

        match token.token_type {
            TokenType::Function => HighlightStyle::fg(CYAN).bold(),
            TokenType::Type => HighlightStyle::fg(MAGENTA).bold(),
            TokenType::Import => HighlightStyle::fg(BLUE),
            TokenType::Keyword => HighlightStyle::fg(BLUE).bold(),
            TokenType::Identifier => HighlightStyle::fg(WHITE),
            TokenType::Literal => HighlightStyle::fg(GREEN),
            TokenType::Operator => HighlightStyle::fg(YELLOW),
            TokenType::Comment => HighlightStyle::fg(BRIGHT_BLACK).italic(),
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

        // Should have signature block
        let has_signature = parse_result.blocks.iter()
            .any(|b| b.block_type == SemanticBlockType::FunctionSignature);
        assert!(has_signature);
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

        let config = ParseConfig::new();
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
            .with_semantic_grouping(false);

        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());
    }

    #[test]
    fn test_natural_code_extraction() {
        let parser = AstRustParser::new();
        let source = r#"
fn print_usage(program_name: &str) {
    println!("Usage: {} <file> [OPTIONS]", program_name);
}
"#;

        let config = ParseConfig::new();
        let result = parser.parse_source(source, config);
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert!(!parse_result.blocks.is_empty());

        // Check that the extracted text looks natural
        let first_block = &parse_result.blocks[0];
        let content = &first_block.tokens[0].content;

        // Should contain natural-looking code, not token stream format
        assert!(content.contains("fn print_usage"));
        assert!(content.contains("program_name: &str"));
        assert!(!content.contains("# ["));  // Should not contain token stream artifacts
    }
}
