# Parsers Module - Language-Specific Code Analysis

## AI Agent Context

Converts source code files into structured semantic blocks for typing practice using AST (Abstract Syntax Tree) parsing for Rust and fallback parsers for other languages. Provides true semantic understanding and accurate code structure analysis.

## Module Structure

- `mod.rs`: Parser factory and concrete enum wrapper
- `traits.rs`: LanguageParser trait and configuration types
- `ast_rust.rs`: AST-based Rust parser with semantic understanding
- `common.rs`: Fallback parser for unsupported languages

## Architecture

### Parser Factory Pattern
```rust
pub enum Parser {
    AstRust(Box<ast_rust::AstRustParser>),
    Common(Box<CommonParser>),
}
```
**Benefits**: Boxed enum avoids large variant issues, maintains type safety without dynamic dispatch

### Trait-Based Extensibility
```rust
pub trait LanguageParser {
    fn parse_source(&self, source: &str, config: ParseConfig) -> Result<ParseResult>;
    fn tokenize_line(&self, line: &str, line_number: usize) -> Result<Vec<Token>>;
    fn group_into_blocks(&self, tokens: Vec<Token>, config: &ParseConfig) -> Result<Vec<SemanticBlock>>;
}
```

## Parsing Strategy

**Pipeline**: Source → AST Parsing → Semantic Analysis → Block Formation → Token Creation

### AST-Based Processing
- Semantic understanding: True code structure analysis via syn crate
- Context awareness: Understands scope, nesting, and relationships
- Accurate boundaries: Respects semantic units (functions, blocks, etc.)
- Token mapping: AST spans mapped to source locations

### Semantic Block Formation
- Hierarchical structure: Functions, impl blocks, structs, enums
- Granular control: Signatures vs bodies, methods vs complete impl blocks
- Smart splitting: Respects semantic boundaries when size limits exceeded
- Configurable complexity: Statement, expression, function, or module level

## Language Support

### AST Rust Parser (`ast_rust.rs`)
- Complete AST analysis using syn crate
- Function signature/body separation
- Generic constraints extraction
- Impl block method separation
- Struct field analysis
- Enum variant extraction

### Common Parser (`common.rs`)
- C-family language support
- Generic construct detection
- Simple complexity scoring
- Unknown language fallback

## Extension Guidelines

### Adding New Language
1. Create AST parser implementing `LanguageParser` trait (preferred)
2. Add language to `Language` enum in `core/mod.rs`
3. Update factory in `parsers/mod.rs`
4. Implement AST visitor pattern for semantic analysis
5. Add comprehensive tests
6. Fallback: Use common parser for basic support

### Configuration Options
- `include_comments`: Comment blocks in training
- `include_imports`: Import/use statements
- `max_block_size`: Auto-split threshold
- `block_granularity`: Statement, expression, function, or module level
- `preserve_signatures`: Separate function signatures from bodies
- `semantic_grouping`: Group related constructs (impl methods)
- `extract_method_chains`: Extract complex method call chains

## Performance Characteristics

- AST Parsing: O(n log n) where n = source length (syn parser complexity)
- Memory: ~300 bytes per token, ~4x source size peak during AST analysis
- Optimizations: Lazy block extraction, incremental parsing, efficient AST traversal
- Caching: Parse once, extract multiple block configurations

## Architecture Constraints

- Error recovery: AST parsing fails gracefully, fallback to common parser
- Memory management: AST trees consume more memory but provide better accuracy
- Threading: Parser instances are thread-safe for read operations
- Semantic accuracy: Prioritizes correctness over parsing speed

Extension points: new AST-based languages via trait implementation, custom semantic analysis, advanced block formation strategies. AST approach enables real-world code pattern recognition for better typing practice.