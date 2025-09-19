# Clikeyrs - Keyboard Trainer for Programmers

## AI Agent Context

Terminal-based typing trainer that parses programming language files into semantic blocks for structured typing practice. Built with trait-based extensibility and modular architecture following SOLID principles.

## Architecture

**Data Flow**: Parse → Dictionary → Iterator → UI  
**Core Modules**: core/ parsers/ dictionary/ ui/  
**Key Patterns**: Trait-based design, Factory pattern, State machine  

### Core Types
- **Language**: Rust, Python, JavaScript, Go support
- **Token/SemanticBlock**: Code elements with type classification  
- **Statistics**: Performance tracking and session management
- **Dictionary**: Block collection with filtering capabilities

### Extension Points
- **New Languages**: Implement `LanguageParser` trait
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
- Memory: <5MB typical usage
- Rendering: 60fps capability  
- Input latency: <10ms response
- Terminal support: 40x10 minimum

## Development Guidelines

**Architecture**: Follow existing trait patterns, comprehensive error handling  
**Testing**: Unit tests for components, integration tests for cross-module functionality  
**Documentation**: Update relevant README.md files for changes  

Each module has detailed README.md with implementation patterns, constraints, and extension guidelines for AI agent maintenance.