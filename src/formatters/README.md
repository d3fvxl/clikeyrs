# Formatters Module - Professional Code Formatting

## AI Agent Context

Transforms raw AST blocks into professionally formatted, properly indented code suitable for typing practice. Uses industry-standard formatting tools like `prettyplease` for Rust with extensible architecture for additional languages.

## Architecture Overview

### Pipeline Position
```
AST Parser → Raw AstBlocks → **FORMATTER** → Formatted Blocks → Dictionary → UI
```

**Purpose**: Bridge between raw AST extraction and typing practice by applying professional formatting standards.

## Module Structure

- `mod.rs`: Core formatter trait and factory functions
- `rust_formatter.rs`: Professional Rust formatter using `prettyplease`

## Core Architecture

### CodeFormatter Trait
```rust
pub trait CodeFormatter {
    fn supported_language(&self) -> Language;
    fn format_block(&self, ast_block: &AstBlock) -> Result<String>;
    fn format_blocks(&self, ast_blocks: &[AstBlock]) -> Result<Vec<String>>;
}
```

**Design Principles**:
- Single responsibility: only formatting, no AST analysis
- Language-specific: each formatter optimized for its language
- Error-resistant: graceful fallbacks when formatting fails

### Formatter Types

#### RustFormatter (Production Quality)
- **Engine**: `prettyplease` crate for industry-standard formatting
- **Features**:
  - Proper 4-space indentation
  - Correct bracket placement (`{` on same line)
  - Professional operator spacing (`x + y` not `x+y`)
  - Normalized whitespace and line breaks
  - Generic constraint formatting
  - Comment preservation

#### FallbackFormatter (Graceful Degradation)
- **Purpose**: Handle unsupported languages or formatter failures
- **Features**:
  - Returns original source text unchanged
  - Ensures pipeline never fails due to formatter issues
  - Basic whitespace normalization option

## Formatting Standards

### Rust Formatting (prettyplease)
```rust
// Input (raw AST block):
"fn messy(x:i32,y:i32)->i32{x+y}"

// Output (professionally formatted):
"fn messy(x: i32, y: i32) -> i32 {
    x + y
}"
```

### Key Quality Metrics
- **Indentation**: Consistent 4-space indentation
- **Spacing**: Proper operator and punctuation spacing
- **Line Breaks**: Logical line breaks for readability
- **Bracket Placement**: Rust-standard brace positioning
- **Comment Preservation**: Maintains developer comments
- **Generic Formatting**: Clean constraint and where clause layout

## Usage Patterns

### Factory Pattern
```rust
let formatter = create_formatter(Language::Rust);
let formatted_blocks = formatter.format_blocks(&ast_blocks)?;
```

### Direct Usage
```rust
let rust_formatter = RustFormatter::new();
let formatted = rust_formatter.format_block(&ast_block)?;
```

### Configuration
```rust
let config = FormatConfig::new()
    .with_max_width(100)
    .with_indent_size(4)
    .with_tabs(false);

let formatter = RustFormatter::with_config(config);
```

## Extension Points

### Adding New Language Formatters

1. **Implement CodeFormatter trait**:
```rust
pub struct PythonFormatter;

impl CodeFormatter for PythonFormatter {
    fn supported_language(&self) -> Language {
        Language::Python
    }
    
    fn format_block(&self, ast_block: &AstBlock) -> Result<String> {
        // Use language-specific formatter (e.g., black, autopep8)
        // Apply professional formatting standards
        // Return formatted code string
    }
}
```

2. **Add to factory**:
```rust
// In create_formatter()
Language::Python => Box::new(PythonFormatter::new()),
```

### Formatting Strategy Options

#### Professional Tool Integration
- **Rust**: `prettyplease` (recommended)
- **Python**: `black` integration potential
- **JavaScript**: `prettier` integration potential
- **Go**: `gofmt` integration potential

#### Fallback Strategies
- **Basic Formatting**: Simple indentation and spacing rules
- **Original Preservation**: Return source unchanged
- **Hybrid Approach**: Combine multiple formatting tools

## Configuration System

### FormatConfig Options
```rust
pub struct FormatConfig {
    pub max_width: usize,        // Line length limit
    pub indent_size: usize,      // Spaces per indent level
    pub use_tabs: bool,          // Tab vs space preference
    pub preserve_line_breaks: bool,  // Keep original breaks
}
```

### Presets
- `FormatConfig::new()`: Standard settings (4 spaces, 100 width)
- `FormatConfig::compact()`: Condensed format (2 spaces, 80 width)
- `FormatConfig::accessible()`: High readability settings

## Error Handling Strategy

### Graceful Degradation
1. **Primary Formatter**: Try professional tool (prettyplease)
2. **Basic Formatting**: Apply simple indentation rules
3. **Fallback**: Return original source text
4. **Never Fail**: Always return some formatted output

### Error Recovery Examples
```rust
impl CodeFormatter for RustFormatter {
    fn format_block(&self, ast_block: &AstBlock) -> Result<String> {
        // Try prettyplease
        if let Ok(formatted) = self.format_rust_code(&ast_block.source_text) {
            return Ok(formatted);
        }
        
        // Fallback to basic formatting
        Ok(self.apply_basic_formatting(&ast_block.source_text))
    }
}
```

## Testing Strategy

### Comprehensive Validation
```rust
#[test]
fn test_format_complex_function() {
    let input = "fn messy(x:i32,y:i32)->i32{if x>y{x}else{y}}";
    let expected = r#"fn messy(x: i32, y: i32) -> i32 {
    if x > y {
        x
    } else {
        y
    }
}"#;
    
    let formatter = RustFormatter::new();
    let result = formatter.format_block(&create_ast_block(input));
    assert_eq!(result.unwrap().trim(), expected);
}
```

### Test Categories
- **Formatting Quality**: Verify proper indentation, spacing, line breaks
- **Edge Cases**: Handle malformed code, complex generics, nested structures
- **Performance**: Ensure formatting completes within reasonable time
- **Fallback**: Test graceful degradation when primary formatter fails
- **Integration**: Validate complete AST → Format → Dictionary pipeline

## Performance Considerations

### Optimization Strategies
- **Caching**: Cache formatted results for identical source blocks
- **Incremental**: Format only changed blocks when possible
- **Streaming**: Process large files in chunks
- **Parallel**: Format independent blocks concurrently

### Performance Targets
- **Small Blocks** (<100 chars): <10ms formatting time
- **Medium Blocks** (100-500 chars): <50ms formatting time
- **Large Blocks** (500+ chars): <200ms formatting time
- **Memory**: <2x source size overhead during formatting

## Architecture Benefits

1. **Professional Quality**: Industry-standard formatting tools
2. **Typing Practice Quality**: Properly formatted code improves skill transfer
3. **Extensible**: Easy to add formatters for new languages
4. **Reliable**: Graceful fallbacks ensure pipeline never fails
5. **Configurable**: Customizable formatting preferences
6. **Testable**: Clear interfaces enable comprehensive validation
7. **Performance**: Efficient formatting with smart caching

## Integration with Pipeline

### Input: AstBlock
```rust
AstBlock {
    block_type: AstBlockType::CompleteFunction,
    language: Language::Rust,
    source_text: "fn add(x:i32,y:i32)->i32{x+y}",
    start_line: 1,
    end_line: 1,
    description: Some("Addition function"),
}
```

### Output: Formatted String
```rust
"fn add(x: i32, y: i32) -> i32 {
    x + y
}"
```

### Dictionary Integration
Formatted strings are converted to SemanticBlocks for existing Dictionary/UI system, maintaining full backward compatibility while providing professional formatting quality.

This architecture enables high-quality typing practice with properly formatted code that reflects real-world programming standards.