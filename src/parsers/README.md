# Parsers Module - Language-Specific Code Analysis

## AI Agent Context

Converts source code files into structured semantic blocks for typing practice. Handles language-specific tokenization, syntax recognition, and semantic grouping through trait-based extensible architecture.

## Module Structure

- `mod.rs`: Parser factory and concrete enum wrapper
- `traits.rs`: LanguageParser trait and configuration types
- `rust.rs`: Rust-specific parser with advanced patterns
- `common.rs`: Fallback parser for unsupported languages

## Architecture

### Parser Factory Pattern
```rust
pub enum Parser {
    Rust(Box<rust::RustParser>),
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

**Pipeline**: Source → Line Processing → Pattern Matching → Token Creation → Block Formation

### Tokenization Logic
- Pattern priority: Keywords before identifiers (prevents misclassification)
- Regex anchoring: Patterns matched at string start (^pattern)
- Fallback strategy: Character-by-character when patterns fail
- Context preservation: Line/column tracking

### Block Formation
- Brace matching: Track `{}` pairs for multi-line constructs
- Line grouping: Consecutive similar lines (imports, comments)
- Size management: Auto-split oversized blocks
- Complexity scoring: Difficulty assessment

## Language Support

### Rust Parser (`rust.rs`)
- Function/struct/enum/impl detection
- 140+ keyword patterns
- Lifetime and generic handling
- Macro recognition

### Common Parser (`common.rs`)
- C-family language support
- Generic construct detection
- Simple complexity scoring
- Unknown language fallback

## Extension Guidelines

### Adding New Language
1. Create parser implementing `LanguageParser` trait
2. Add language to `Language` enum in `core/mod.rs`
3. Update factory in `parsers/mod.rs`
4. Define language-specific regex patterns
5. Add comprehensive tests

### Configuration Options
- `include_comments`: Comment blocks in training
- `include_imports`: Import/use statements
- `max_block_size`: Auto-split threshold
- `complexity_threshold`: Minimum difficulty filter

## Performance Characteristics

- Time: O(n) where n = source length
- Memory: ~100 bytes per token, ~2x source size peak
- Optimizations: Compiled regex patterns, string interning, streaming for large files

## Architecture Constraints

- Error recovery: Continue parsing after errors, return partial results
- Memory management: Temporary vectors during grouping, efficient string handling
- Threading: Parser instances are not thread-safe, create per-thread

Extension points: new languages via trait implementation, custom tokenization patterns, block formation strategies. See individual source files for detailed implementation patterns.