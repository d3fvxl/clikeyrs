# Clikeyrs - Keyboard Trainer for Programmers

## AI Agent Context

Terminal-based typing trainer that uses AST (Abstract Syntax Tree) parsing to extract semantic blocks from programming language files for structured typing practice. Built with trait-based extensibility and modular architecture following SOLID principles.

## Architecture

**Data Flow**: AST Parse → Semantic Blocks → Dictionary → Iterator → UI
**Core Modules**: core/ parsers/ dictionary/ ui/
**Key Patterns**: AST-based parsing, Trait-based design, Factory pattern, State machine

### Core Types
- **Language**: Rust (AST-based), Python, JavaScript, Go support
- **Token/SemanticBlock**: AST-derived code elements with semantic classification
- **Statistics**: Performance tracking and session management
- **Dictionary**: Block collection with filtering capabilities

### AST Parser Features
- **Semantic Understanding**: True code structure analysis
- **Smart Block Formation**: Function signatures, bodies, impl blocks, generic constraints
- **Configurable Granularity**: Statement, expression, function, or module level
- **Real-world Code Patterns**: Practice actual programming constructs

### Extension Points
- **New Languages**: Implement `LanguageParser` trait with AST support
- **UI Components**: Add widgets following SOLID principles
- **Themes**: Create new themes in `ui/theme/`

## Build & Usage

```bash
cargo build --release
clikeyrs src/main.rs                    # Basic usage
clikeyrs script.py --time 15            # With time limit
clikeyrs main.go --debug --no-comments  # Debug mode
```

## Performance Targets
- Memory: <10MB typical usage (includes AST parsing overhead)
- Rendering: 60fps capability
- Input latency: <10ms response
- AST Parsing: <500ms for typical files
- Terminal support: 40x10 minimum

## Development Guidelines

**Architecture**: Follow existing trait patterns, comprehensive error handling
**Testing**: Unit tests for components, integration tests for cross-module functionality
**Documentation**: Update relevant README.md files for changes

Each module has detailed README.md with implementation patterns, constraints, and extension guidelines for AI agent maintenance.
