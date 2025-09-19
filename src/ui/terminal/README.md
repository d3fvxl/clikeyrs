# Terminal Implementation - Core Application Management

## AI Agent Context

Core terminal application implementation for Clikeyrs, managing complete training session lifecycle, event processing, layout management, and application state. Provides main interface between UI widgets and training logic.

## File Structure

- `mod.rs`: Public exports and main trainer implementation
- `app.rs`: Application state management and lifecycle
- `events.rs`: Event processing and input handling
- `layout.rs`: Responsive layout calculations and management

## Architecture

### Application State Management
```rust
pub enum AppState {
    MainMenu { selected_option: usize },
    Training { block: SemanticBlock, progress: f64 },
    Paused { resume_data: ResumeData },
    Results { summary: SessionSummary },
    Settings { current_tab: SettingsTab },
    Help { page: usize },
    Exiting,
}
```

**Design**: Clear state transitions, context preservation, immutable updates, error recovery

### Event Processing
```rust
pub struct EventManager {
    event_queue: VecDeque<InputEvent>,
    key_bindings: KeyBindings,
    repeat_filter: RepeatFilter,
}

pub enum InputAction {
    Quit, Pause, Resume, NextBlock, ChangeTheme, ShowHelp,
    Character(char), Backspace, Enter,
}
```

**Features**: Non-blocking event processing, key repeat filtering, context-specific bindings

### Layout Management
```rust
pub struct LayoutManager {
    terminal_size: (u16, u16),
    layout_cache: HashMap<LayoutKey, Layout>,
    constraints: LayoutConstraints,
}

pub struct Layout {
    pub header: Rect,
    pub content: Rect,
    pub progress: Rect,
    pub stats: Rect,
    pub footer: Rect,
}
```

**Features**: Responsive design, minimum size requirements, cached calculations

## Main Implementation

### Core Trainer
```rust
pub struct ModernTerminalTrainer {
    app_controller: AppController,
    event_manager: EventManager,
    layout_manager: LayoutManager,
    theme_manager: ThemeManager,
    widget_manager: WidgetManager,
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}
```

### Training Session Flow
```rust
impl ModernTrainer for ModernTerminalTrainer {
    fn run_session(&mut self, session: &mut TrainingSession) -> Result<SessionSummary, UiError> {
        self.initialize()?;
        
        // Main event loop
        while !self.should_quit && !session.is_complete() {
            self.process_events()?;
            self.update_state(session)?;
            self.render_frame()?;
            thread::sleep(Duration::from_millis(16)); // ~60 FPS
        }
        
        self.cleanup()?;
        Ok(session.finish()?)
    }
}
```

## Event Processing

### Key Bindings
```rust
// Global bindings
Ctrl+C -> Quit
Esc -> Back
F1 -> ShowHelp
F2 -> ChangeTheme

// Training-specific
Space -> Pause
Ctrl+R -> RestartBlock
```

### Input Handling
- Pattern priority: Context-specific bindings before global
- Repeat filtering: Prevent accidental rapid inputs
- Character processing: Direct typing in training mode
- State validation: Ensure valid transitions

## Layout System

### Responsive Design
- **Minimum size**: 40x10 characters
- **Optimal size**: 80x24 characters  
- **Layout caching**: Performance optimization for repeated calculations
- **State-specific layouts**: Different arrangements for different app states

### Layout Calculation Strategy
1. Check minimum size requirements
2. Calculate layout based on current app state
3. Cache computed layout for reuse
4. Handle terminal resize events

## Performance Characteristics

- **Memory**: <3MB for terminal application state
- **Rendering**: Target 60 FPS with adaptive throttling
- **Input latency**: <5ms from keypress to action
- **Event processing**: Non-blocking with efficient queue management

## Error Handling

### Error Categories
- **TerminalTooSmall**: Handle insufficient terminal size
- **InvalidStateTransition**: Prevent invalid state changes
- **LayoutError**: Graceful layout calculation failures
- **EventError**: Input processing error recovery

### Recovery Strategies
- Graceful degradation for small terminals
- Return to previous valid state on errors
- Clear error messages with recovery suggestions
- Ensure terminal restoration on failures

## Usage Examples

### Basic Session
```rust
let mut trainer = ModernTerminalTrainer::new()?;
trainer.set_theme(Theme::dark())?;

let mut session = dictionary.create_session(config);
let summary = trainer.run_session(&mut session)?;
```

### Custom Event Handling
```rust
// Add custom key binding
trainer.event_manager_mut().add_binding(key!(F3), InputAction::Custom("export".to_string()));

// Add action handler
trainer.add_action_handler(|action| {
    if let InputAction::Custom(name) = action {
        if name == "export" { export_session()?; }
    }
    Ok(())
});
```

## Architecture Constraints

- **State management**: Clear transitions, immutable updates, event-driven changes
- **Event handling**: Non-blocking processing, context-aware bindings, repeat filtering
- **Layout management**: Responsive design, cached calculations, minimum size enforcement
- **Resource cleanup**: Proper terminal restoration, memory management, error recovery

## Extension Guidelines

### Adding New States
1. Add variant to `AppState` enum
2. Implement state transition logic
3. Add layout calculation for new state
4. Update event handling as needed
5. Add comprehensive tests

### Custom Key Bindings
1. Define new `InputAction` variants
2. Add binding to `KeyBindings`
3. Implement action handler
4. Test across different contexts
5. Document new bindings

### Layout Enhancements
1. Extend `Layout` struct if needed
2. Add calculation logic in `LayoutManager`
3. Test responsive behavior
4. Validate minimum size requirements
5. Update caching strategy

Extension points: new application states, custom event handling, enhanced layouts, performance optimizations. See individual source files for detailed implementation patterns.