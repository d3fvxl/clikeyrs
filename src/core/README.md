# Core Module - Fundamental Types and Abstractions

## AI Agent Context

Defines fundamental types used throughout Clikeyrs: tokens, semantic blocks, statistics, and core enumerations. Foundation layer for the typing trainer architecture.

## Module Structure

- `mod.rs`: Language enum and public exports
- `token.rs`: Token and SemanticBlock definitions
- `statistics.rs`: Performance metrics and training results
- `error.rs`: Core error types

## Key Types

### Language System
```rust
pub enum Language { Rust, Python, JavaScript, Go }
```
**Extension**: Add enum variant → implement methods → update parser factory

### Token Classification
```rust
pub enum TokenType { Keyword, Identifier, Operator, Literal, Punctuation, Comment, Whitespace }
pub struct Token { content, token_type, line, column, language }
```
**Tokenization**: Pattern priority (keywords before identifiers), context-aware positioning

### Semantic Blocks
```rust
pub struct SemanticBlock { tokens, block_type, complexity, start_line, end_line }
pub enum SemanticBlockType { FunctionDefinition, TypeDefinition, Expression, CommentBlock, ImportGroup, ControlFlow }
```
**Formation**: Semantic grouping, size optimization, complexity scoring

### Statistics System
```rust
pub struct Statistics { words_per_minute, accuracy_percentage, total_characters, errors, session_time }
pub enum TrainingResult { Perfect, Excellent, Good, Fair, Poor }
```
**Calculations**: 5 chars = 1 word, multi-dimensional result classification

## Design Patterns

**Type Safety**: Validated construction, immutable core data, impossible invalid states
**Performance**: Lazy evaluation, caching, iterator patterns, minimal allocations
**Extensibility**: Metric addition, new result categories, custom block types

## Usage Patterns
- Token creation in parsers
- Statistics collection during training
- Block filtering in dictionary
- Result classification from performance

## Architecture Constraints
- Memory: ~100 bytes per token, ~50 bytes per block metadata
- Threading: Send + Sync support, atomic statistics updates
- Error handling: Early validation, context preservation, type safety

Extension points: new token types, semantic block types, additional statistics. See individual source files for implementation details.