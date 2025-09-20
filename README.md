# Clikeyrs - Keyboard Trainer for Programmers

## AI Agent Context

Terminal-based typing trainer that uses professional AST (Abstract Syntax Tree) parsing to extract and format semantic code blocks for structured typing practice. Built with clean architecture following SOLID principles and modern formatting standards.

## New Architecture (v2.0)

**Data Flow**: File → AST Parse → Professional Format → Dictionary → Iterator → UI
**Core Modules**: core/ parsers/ formatters/ dictionary/ ui/
**Key Innovation**: Separation of AST extraction from formatting using industry-standard tools

### Pipeline Overview
```
┌──────────┐    ┌─────────────┐    ┌──────────────┐    ┌────────────┐    ┌────┐
│   File   │ -> │ AST Parser  │ -> │  Formatter   │ -> │ Dictionary │ -> │ UI │
│          │    │ (syn crate) │    │(prettyplease)│    │            │    │    │
└──────────┘    └─────────────┘    └──────────────┘    └────────────┘    └────┘
```

### Core Architecture Components

#### AST Layer
- **AstBlock**: Raw AST blocks with source text, line ranges, and descriptions
- **AstParser**: Clean interface for extracting semantic blocks from AST
- **Language Detection**: Automatic language identification from file extensions

#### Formatting Layer  
- **Professional Formatters**: Uses `prettyplease` for Rust, extensible for other languages
- **Proper Indentation**: 4-space indentation, correct bracket placement
- **Clean Spacing**: Normalized operator spacing, proper line breaks
- **Fallback Support**: Graceful handling when formatters unavailable

#### Dictionary Layer
- **Block Collection**: Curated semantic blocks optimized for typing practice
- **Size Filtering**: Appropriate block sizes (10-200 characters typical)
- **Meaningful Descriptions**: Context-aware descriptions for each block
- **Session Management**: Configurable practice sessions with statistics

### AST Parser Features
- **True Semantic Understanding**: Function signatures, bodies, impl blocks, structs
- **Smart Block Formation**: Separates signatures from bodies for focused practice
- **Configurable Granularity**: Statement, expression, function, or module level
- **Real-world Patterns**: Practice actual programming constructs with proper formatting

### Professional Code Formatting
- **Industry Standards**: Uses `prettyplease` for production-quality Rust formatting
- **Consistent Style**: Proper indentation, spacing, and line breaks
- **Readable Output**: Code blocks formatted for optimal typing practice
- **Language Extensible**: Framework supports adding formatters for new languages

### Extension Points
- **New Languages**: Implement `AstParser` trait + language-specific formatter
- **Custom Formatters**: Add formatters implementing `CodeFormatter` trait  
- **UI Components**: Add widgets following existing theme system
- **Themes**: Create new themes in `ui/theme/`

## Build & Usage

```bash
cargo build --release
clikeyrs src/main.rs                    # Uses new AST → Format pipeline
clikeyrs script.py --time 15            # Fallback to legacy parser
clikeyrs main.go --debug --no-comments  # Debug shows parsed & formatted blocks
```

### Command Line Options
- `--debug`: Show detailed parsing and formatting analysis with complete code blocks
- `--debug-verbose`: Show all blocks with full formatting details (use for comprehensive validation)
- `--time <minutes>`: Set session duration
- `--no-comments`: Exclude comment blocks
- `--include-imports`: Include import/use statements

## Debug Mode Features

The enhanced debug mode provides complete visibility into code block extraction and formatting:

### Debug Output Shows:
- **Block Types**: Function signatures/bodies, structs, enums, impl blocks, etc.
- **Complete Source Code**: Full original AST-extracted blocks (no truncation)
- **Formatting Results**: Before/after comparison when formatting is applied
- **Processing Statistics**: Extraction success rates, block counts, quality metrics
- **Validation Data**: Empty blocks, size distribution, parsing accuracy

### Debug Usage:
```bash
clikeyrs examples/sample.rs --debug           # Show first 5 blocks with complete content
clikeyrs examples/sample.rs --debug-verbose   # Show all blocks with formatting details
```

### Typical Debug Output:
```
🔍 DEBUG MODE - Code Block Extraction & Formatting
Language: Rust | Parser: AST | Formatter: prettyplease
Extracted: 9 blocks | Formatted: 9 blocks | Success: 100%

 1. Function Signature | Lines 15-16 | 58 chars
    ┌─ Original Source:
    │ pub fn new() -> Self {
    │     Self { value: 0 }
    ├─ Formatted Output:
    │ pub fn new() -> Self {
    │     Self { value: 0 }
    └─ ✨ Formatting applied
```

## Performance Targets
- Memory: <15MB typical usage (includes AST + formatting overhead)
- Rendering: 60fps capability  
- Input latency: <10ms response
- AST Parsing: <500ms for typical files
- Code Formatting: <200ms for typical blocks
- Terminal support: 40x10 minimum

## Development Guidelines

### Architecture Principles
- **Separation of Concerns**: AST parsing separate from formatting
- **Single Responsibility**: Each component has one clear purpose
- **Professional Quality**: Uses industry-standard formatting tools
- **Extensibility**: Easy to add new languages and formatters

### Code Quality Standards
- **Comprehensive Testing**: Unit tests with multiline string comparisons
- **Error Handling**: Graceful fallbacks when components unavailable
- **Documentation**: Update relevant README.md files for changes
- **Performance**: Efficient parsing and formatting for smooth UX
- **Debug Validation**: Use `--debug` mode to verify parsing accuracy and formatting results

### Testing Strategy
- **AST Parser Tests**: Validate logical code extraction and natural block formation
- **Formatter Tests**: Verify proper indentation, spacing, and professional formatting
- **Integration Tests**: Test complete AST → Format → Dictionary pipeline
- **Debug Validation**: Use debug mode to manually verify parsing and formatting accuracy
- **UI Tests**: Ensure formatted blocks work correctly in training sessions

## Language Support

### Full AST Support (Recommended)
- **Rust**: Complete AST analysis + `prettyplease` formatting
  - Function signatures/bodies separated
  - Impl block methods extracted individually  
  - Proper generic constraint formatting
  - Professional indentation and spacing

### Fallback Support
- **Python, JavaScript, Go**: Basic parsing with simple formatting
- **Unknown Languages**: Text-based block extraction

## Architecture Benefits

1. **Professional Quality**: Industry-standard code formatting
2. **Clean Separation**: AST extraction independent of formatting concerns
3. **Extensible Design**: Easy to add new languages and formatters
4. **Optimal Practice**: Properly formatted code improves typing skill transfer
5. **Maintainable**: Clear responsibilities and SOLID architecture
6. **Performance**: Efficient pipeline with smart caching and fallbacks

Each module has detailed README.md with implementation patterns, constraints, and extension guidelines for development and maintenance.