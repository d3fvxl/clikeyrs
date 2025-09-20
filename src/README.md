# Source Code Architecture - Clikeyrs v2.0

## AI Agent Context

Core implementation of Clikeyrs keyboard trainer with new AST → Format → Dictionary pipeline. Architecture follows SOLID principles with clean separation between AST extraction and professional code formatting.

## Module Structure

**Entry Points:**
- `main.rs`: CLI application with new AST → Format pipeline
- `lib.rs`: Public API and module exports including formatters
- `config.rs`: Configuration management with validation

**Core Modules:**
- `core/`: Fundamental types including new `AstBlock` and `AstBlockType`
- `parsers/`: AST-based code analysis with `AstParser` trait
- `formatters/`: Professional code formatting using industry tools (NEW)
- `dictionary/`: Block management with formatted block support
- `ui/`: Terminal interface with theming (unchanged)

## Key Architectural Innovations

**Clean Separation**: AST extraction completely separate from formatting concerns
**Professional Quality**: Uses `prettyplease` for industry-standard Rust formatting
**Dual Pipeline**: New AST pipeline with fallback to legacy for unsupported languages
**Extension Points**: Easy addition of new language formatters

## New Data Flow

```
File → Language Detection → AST Parser → Professional Formatter → Dictionary → Session → UI
     ↘ (fallback) → Legacy Parser → Basic Blocks → Dictionary → Session → UI
```

## Pipeline Components

### AST Layer (NEW)
- **AstParser trait**: Clean interface for AST extraction
- **AstBlock type**: Raw semantic blocks with source text preservation
- **Language-specific parsers**: True semantic understanding via AST analysis

### Formatting Layer (NEW) 
- **CodeFormatter trait**: Professional code formatting interface
- **RustFormatter**: Uses `prettyplease` for production-quality formatting
- **FallbackFormatter**: Graceful degradation for unsupported cases

### Legacy Compatibility
- **LanguageParser trait**: Maintained for backward compatibility
- **Parser enum**: Unified interface supporting both pipelines
- **Automatic fallback**: Seamless degradation when AST parser unavailable

## Extension Guidelines

**New AST-Based Languages:**
1. Implement `AstParser` trait with language-specific AST library
2. Implement `CodeFormatter` trait with professional formatting tool
3. Add to factory functions in `parsers/mod.rs` and `formatters/mod.rs`
4. Add language to `Language` enum in `core/mod.rs`

**New Formatters:**
1. Implement `CodeFormatter` trait
2. Integrate language-specific formatting tools (black, prettier, gofmt)
3. Add comprehensive tests with multiline string comparisons
4. Handle graceful fallbacks for formatting failures

## Performance Targets (Updated)

- Memory: <15MB typical usage (includes AST + formatting overhead)
- Input latency: <10ms response
- Rendering: 60fps capability
- AST Parsing: <500ms for typical files
- Code Formatting: <200ms for typical blocks
- Pipeline switching: <50ms fallback time

## Architecture Benefits

1. **Professional Quality**: Industry-standard code formatting improves typing skill transfer
2. **Clean Separation**: AST concerns separate from formatting concerns (SOLID)
3. **Extensible Design**: Easy to add new languages with proper AST + formatting
4. **Reliable Pipeline**: Graceful fallbacks ensure system never fails
5. **Maintainable Code**: Clear responsibilities and comprehensive testing
6. **Performance Optimized**: Efficient parsing and formatting with smart caching

## Testing Strategy

- **AST Parser Tests**: Validate semantic block extraction accuracy
- **Formatter Tests**: Verify professional formatting with multiline comparisons  
- **Integration Tests**: Test complete AST → Format → Dictionary pipeline
- **Fallback Tests**: Ensure graceful degradation when components unavailable
- **Performance Tests**: Monitor memory usage and processing times

See individual module README.md files for detailed implementation patterns, constraints, and extension guidelines for the new architecture.