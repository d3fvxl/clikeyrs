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
- **True Semantic Understanding**: Complete functions, function signatures, impl blocks, structs, enums
- **Control Flow Block Extraction**: Loops, conditionals, and match expressions as compilable practice units
- **Smart Block Separation**: Extracts both complete functions AND separate signatures for focused practice
- **Professional Quality**: Uses `syn` crate for accurate Rust AST parsing with deep expression analysis
- **Real-world Patterns**: Practice actual programming constructs including control flow with proper formatting

### Professional Code Formatting
- **Industry Standards**: Uses `prettyplease` for production-quality Rust formatting
- **100% Success Rate**: All AST blocks get properly formatted (no "formatting needed" blocks)
- **Consistent Style**: Proper indentation, spacing, punctuation, and line breaks
- **Complete Functions**: Both signatures and full function bodies formatted consistently
- **Compilable Control Blocks**: Control flow blocks wrapped in functions for proper formatting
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
clikeyrs main.go --debug --no-comments  # Debug shows complete parsed & formatted blocks
clikeyrs file.rs --seed 12345           # Reproducible shuffle with specific seed
```

### Command Line Options
- `--debug`: Show detailed parsing and formatting analysis with complete code blocks (first 5 blocks)
- `--debug-verbose`: Show all blocks with full formatting details (comprehensive validation)
- `--time <minutes>`: Set session duration
- `--seed <number>`: Set random seed for reproducible shuffle (competitions, debugging)
- `--no-comments`: Exclude comment blocks
- `--include-imports`: Include import/use statements

**Note**: Control flow blocks (for/while/loop, if/if-let, match expressions) are automatically extracted for Rust files when using the AST parser. These blocks are formatted as compilable practice units.

## Enhanced Debug Mode Features

The debug mode provides complete visibility into AST parsing and professional code formatting:

### Debug Output Shows:
- **Extracted AST Blocks**: Function signatures, complete functions, structs, enums, impl blocks, control flow blocks, etc.
- **Complete Source Code**: Full AST-tokenized blocks (no truncation or hiding)
- **Professional Formatting**: Before/after comparison using `prettyplease` formatter
- **Processing Statistics**: 100% formatting success rates, block counts, quality metrics
- **Validation Data**: Block type distribution, size analysis, parsing accuracy

### Debug Usage:
```bash
clikeyrs examples/sample.rs --debug           # Show first 5 blocks with complete content
clikeyrs examples/sample.rs --debug-verbose   # Show all blocks with formatting details
```

### Typical Debug Output:
```
🔍 DEBUG MODE - Code Block Extraction & Formatting
Language: Rust | Parser: AST | Formatter: prettyplease
Extracted: 15 blocks | Formatted: 15 blocks | Success: 100%

 1. Function Signature | Lines 5-5 | 40 chars
    ┌─ Original Source:
    │ fn print_usage (program_name : & str) {}
    ├─ Formatted Output:
    │ fn print_usage(program_name: &str) {}
    └─ ✨ Formatting applied

 2. Complete Function | Lines 5-5 | 183 chars
    ┌─ Original Source:
    │ fn print_usage (program_name : & str) { println ! (...) ; }
    ├─ Formatted Output:
    │ fn print_usage(program_name: &str) {
    │     println!("Usage: {} <file> [OPTIONS]", program_name);
    │     println!();
    │ }
    └─ ✨ Formatting applied

 3. For Loop | Lines 1-1 | 95 chars
    ┌─ Original Source:
    │ fn practice_for_loop() {
    │     for i in 0 .. 10 { println ! ("{}" , i) ; }
    │ }
    ├─ Formatted Output:
    │ fn practice_for_loop() {
    │     for i in 0..10 {
    │         println!("{}", i);
    │     }
    │ }
    └─ ✨ Formatting applied

 4. Match Expression | Lines 1-1 | 145 chars
    ┌─ Original Source:
    │ fn practice_match_expression() -> i32 {
    │     match result { Ok (value) => value , Err (_) => 0 , }
    │ }
    ├─ Formatted Output:
    │ fn practice_match_expression() -> i32 {
    │     match result {
    │         Ok(value) => value,
    │         Err(_) => 0,
    │     }
    │ }
    └─ ✨ Formatting applied
```

### Key Debug Improvements:
- **100% Formatting Success**: All blocks now get properly formatted by `prettyplease`
- **Function Signature Extraction**: Separate signature blocks for focused typing practice
- **Control Flow Block Extraction**: Loops, conditionals, and match expressions as compilable units
- **Complete Block Visibility**: No truncated "..." - see full source and formatted output
- **Professional Control Block Formatting**: Control flow wrapped in functions for proper formatting
- **Validation Ready**: Easily verify parsing accuracy and formatting quality
- **Seed Reproducibility**: Use `--seed` to get identical block order for comparison testing

## Performance Targets
- Memory: <15MB typical usage (includes AST + formatting overhead)
- Rendering: 60fps capability  
- Input latency: <10ms response
- AST Parsing: <500ms for typical files
- Code Formatting: <200ms for typical blocks
- Shuffle Generation: <1ms for typical block counts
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
- **Debug Validation**: Use `--debug` mode to verify 100% parsing accuracy and formatting success

### Testing Strategy
- **AST Parser Tests**: Validate logical code extraction and natural block formation
- **Formatter Tests**: Verify proper indentation, spacing, and professional formatting
- **Integration Tests**: Test complete AST → Format → Dictionary pipeline
- **Debug Validation**: Use debug mode to verify all blocks are properly parsed and formatted
- **UI Tests**: Ensure formatted blocks work correctly in training sessions

## Language Support

### Full AST Support (Recommended)
- **Rust**: Complete AST analysis + `prettyplease` formatting
  - Function signatures/bodies separated
  - **Control flow blocks**: for/while/loop, if/if-let, match expressions
  - Impl block methods extracted individually  
  - Proper generic constraint formatting
  - Professional indentation and spacing
  - Configurable match arm separation

### Fallback Support
- **Python, JavaScript, Go**: Basic parsing with simple formatting
- **Unknown Languages**: Text-based block extraction

## Architecture Benefits

1. **Professional Quality**: Industry-standard code formatting with 100% success rate
2. **Clean Separation**: AST extraction independent of formatting concerns
3. **Complete Block Coverage**: Functions, control flow, and all language constructs extracted
4. **Compilable Practice Units**: Control blocks wrapped as valid, formattable Rust code
5. **Optimal Practice**: Properly formatted code improves typing skill transfer  
6. **Debug Transparency**: Full visibility into parsing and formatting pipeline
7. **Reproducible Sessions**: Pseudo-random shuffle with configurable seeds for competitions
8. **Maintainable**: Clean code with unused methods removed, SOLID architecture
9. **Performance**: Efficient pipeline with smart caching and fallbacks
10. **Configurable Extraction**: Fine-grained control over which block types to practice

Each module has detailed README.md with implementation patterns, constraints, and extension guidelines for development and maintenance.