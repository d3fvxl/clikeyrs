# Source Code Architecture - Clikeyrs

## AI Agent Context

Core implementation of Clikeyrs keyboard trainer. Architecture follows SOLID principles with trait-based extensibility and clear separation of concerns.

## Module Structure

**Entry Points:**
- `main.rs`: CLI application with argument parsing
- `lib.rs`: Public API and module exports  
- `config.rs`: Configuration management with validation

**Core Modules:**
- `core/`: Fundamental types and abstractions
- `parsers/`: Language-specific code analysis  
- `dictionary/`: Block management and session orchestration
- `ui/`: Terminal interface with theming

## Key Patterns

**Trait-Based Design**: `LanguageParser` trait for extensibility
**Factory Pattern**: Boxed enum for parser creation (avoids large variants)
**Error Handling**: Unified `Error` enum with `Result<T>` throughout
**Configuration**: Hierarchical config with size-based presets

## Data Flow

```
File → Language Detection → Parser → Tokenization → Blocks → Dictionary → Session → UI
```

## Extension Guidelines

**New Languages:**
1. Implement `LanguageParser` trait
2. Add to `Language` enum in `core/mod.rs`
3. Update factory in `parsers/mod.rs`

**UI Components:**
1. Follow widget patterns with theme integration
2. Implement proper event handling
3. Add comprehensive tests

## Performance Targets

- Memory: <5MB typical usage
- Input latency: <10ms response  
- Rendering: 60fps capability
- Parsing: <100ms for typical files

## Architecture Constraints

**Type Safety**: Strong typing prevents invalid states
**Memory Management**: Boxed enums, efficient iterators, lazy evaluation
**Modularity**: Single responsibility, loose coupling, dependency injection

See individual module README.md files for detailed implementation patterns and constraints.