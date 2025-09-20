# Dictionary Module - Block Management and Session Orchestration

## AI Agent Context

Manages collections of semantic blocks and orchestrates training sessions. Provides filtering, iteration, and session management capabilities for structured typing practice with configurable block selection and progress tracking.

## Module Structure

- `mod.rs`: Dictionary storage and block management
- `iterator.rs`: Configurable traversal with filtering and shuffling
- `types.rs`: Training session lifecycle and progress tracking

## Architecture

### Data Flow
```
Parse Results → Dictionary → Session Config → Block Filtering → Iterator → Training
```

### Core Components
- **Dictionary**: Block collection with metadata and filtering
- **SessionConfig**: Training parameters and constraints
- **TrainingSession**: Complete session lifecycle management
- **DictionaryIterator**: Configurable block traversal with state tracking

## Dictionary Management

### Structure
```rust
pub struct Dictionary {
    blocks: Vec<SemanticBlock>,
    language: Language,
    metadata: DictionaryMetadata,
}
```

**Design**: Immutable core, metadata caching, multi-source support, language consistency

### Creation Patterns
```rust
// Single file
let dictionary = Dictionary::from_parse_result(parse_result, "main.rs".to_string());

// Multiple files (same language)
let dictionary = Dictionary::from_multiple_results(results)?;
```

### Filtering
- Size-based: `filter_by_size_range(min, max)`
- Type-based: `blocks_with_type(block_type)`
- Session-based: Applied automatically in `create_session()`

## Iterator System

### Configuration
```rust
pub struct IteratorConfig {
    pub shuffle: bool,
    pub shuffle_seed: Option<u64>,
    pub repeat: bool,
    pub max_iterations: Option<usize>,
    pub filter: BlockFilter,
    pub prioritize_unseen: bool,
}
```

**Features**: Pseudo-random shuffling with configurable seeds, repeat modes, block filtering, progress tracking

### Usage
```rust
// Basic iteration (random shuffle)
for block in dictionary.iter() { }

// Reproducible shuffle with seed
let config = IteratorConfig::default()
    .with_shuffle(true)
    .with_seed(12345);
let iter = dictionary.iter_with_config(config);

// Competition mode - same seed produces identical order
let competition_config = IteratorConfig::default().with_seed(999);
```

## Session Management

### Lifecycle
```rust
pub enum SessionState { NotStarted, Active, Paused, Completed, Stopped }
```

**State Machine**: Clear transitions, context preservation, immutable updates

### Configuration
```rust
pub struct SessionConfig {
    pub max_duration: Option<Duration>,
    pub block_limit: Option<usize>,
    pub shuffle_seed: Option<u64>,
    pub target_accuracy: f64,
    pub target_wpm: f64,
    // ... filtering options
}
```

**Presets**: `beginner()`, `intermediate()`, `advanced()`

### Usage
```rust
// Standard session
let config = SessionConfig::intermediate()
    .with_duration(Duration::from_secs(15 * 60));
let mut session = dictionary.create_session(config);

// Reproducible session for competitions
let competition_config = SessionConfig::intermediate()
    .with_seed(12345)
    .with_duration(Duration::from_secs(10 * 60));

while let Some(block) = session.next_block()? {
    let result = train_on_block(&block)?;
    session.complete_block(result)?;
}

let summary = session.finish()?;
```

## Performance Characteristics

- Memory: ~200 bytes per block + metadata, scales linearly
- Time: O(n) creation, O(n) filtering, O(n) shuffle, O(1) session operations
- Scalability: Tested up to 10,000 blocks, stable memory over long sessions
- Shuffle: Proper Fisher-Yates algorithm, <1ms for typical block counts

## Architecture Constraints

- **Threading**: Immutable dictionary safe for concurrent reads, session isolation
- **Memory**: Block ownership (dictionary owns, iterators clone), lazy evaluation
- **Error Handling**: Language conflicts rejected early, clear state transition errors

## Extension Points

**Filtering**: Add new filter types (complexity, difficulty, custom predicates)
**Session Behaviors**: Adaptive difficulty, performance-based adjustments, seed-based challenges
**Statistics**: Trend analysis, performance recommendations, reproducible benchmarks

See individual source files for detailed implementation patterns and usage examples.