# Widget System - Modular UI Components

## AI Agent Context

Modular, reusable UI components that follow SOLID principles with clean separation of concerns. Each widget is self-contained with theme integration and event handling capabilities.

## File Structure

- `mod.rs`: Widget exports and common utilities
- `code_display.rs`: Main typing interface widget
- `progress_indicator.rs`: Progress visualization components
- `stats_panel.rs`: Live statistics display
- `message_box.rs`: Modal dialogs and notifications

## Core Widget Architecture

### Base Widget Trait
```rust
pub trait Widget {
    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme);
    fn min_size(&self) -> (u16, u16);
    fn preferred_size(&self) -> (u16, u16);
    fn handle_event(&mut self, event: &Event) -> bool;
    fn update(&mut self, data: &dyn Any);
}
```

**Design**: Single responsibility, theme integration, event handling, responsive sizing, data binding

### Shared Utilities
```rust
pub mod utils {
    pub fn draw_border(area: Rect, buf: &mut Buffer, theme: &Theme, title: Option<&str>);
    pub fn center_text(text: &str, area: Rect) -> Rect;
    pub fn truncate_text(text: &str, max_width: usize) -> String;
}
```

## Widget Components

### CodeDisplayWidget
```rust
pub struct CodeDisplayWidget {
    content: String,
    cursor_position: usize,
    typed_content: String,
    error_positions: Vec<usize>,
    show_line_numbers: bool,
    typing_state: TypingState,
}
```

**Features:**
- Character-by-character feedback with real-time indicators
- Error highlighting with visual feedback for mistakes
- Cursor positioning with clear current location
- Optional line numbers
- Clean styling without syntax highlighting complexity

### ProgressIndicatorWidget
```rust
pub struct ProgressIndicatorWidget {
    progress: f64,
    style: ProgressStyle,
    show_percentage: bool,
    show_time_estimate: bool,
}

pub enum ProgressStyle { LinearBar, Percentage }
```

**Features:**
- Two essential styles (linear bar, percentage display)
- Time estimates based on current progress
- Customizable appearance with different characters
- Responsive width adapts to available space

### StatsPanelWidget
```rust
pub struct StatsPanelWidget {
    statistics: Statistics,
    layout_style: StatsLayout,
    update_frequency: Duration,
}

pub enum StatsLayout { Compact, Standard, Detailed, Grid }
```

**Features:**
- Live statistics (WPM, accuracy, errors) with real-time updates
- Multiple layout styles for different screen sizes
- Performance indicators with visual feedback
- Color coding based on performance

### MessageBoxWidget
```rust
pub struct MessageBoxWidget {
    message: String,
    message_type: MessageType,
    buttons: Vec<Button>,
    auto_dismiss: Option<Duration>,
}

pub enum MessageType { Info, Success, Warning, Error }
```

**Features:**
- Modal dialogs with keyboard navigation
- Multiple message types with appropriate styling
- Auto-dismiss functionality for temporary messages
- Responsive sizing adapts to content length

## Usage Patterns

### Widget Integration
```rust
let mut code_widget = CodeDisplayWidget::new("fn main() {}");
code_widget.show_line_numbers(true);

let mut progress = ProgressIndicatorWidget::new(ProgressStyle::LinearBar);
let mut stats = StatsPanelWidget::new(StatsLayout::Grid);

// Apply theme
let theme = theme_manager.current_theme();
code_widget.apply_theme(theme);
progress.apply_theme(theme);
```

### Event Handling Chain
```rust
fn handle_event(&mut self, event: &Event) -> bool {
    if self.code_widget.handle_event(event) {
        return true;
    }
    
    if let Some(ref mut msg) = self.message_box {
        if msg.handle_event(event) {
            return true;
        }
    }
    
    false // Event not handled
}
```

### Dynamic Updates
```rust
// Update during typing session
self.code_widget.process_keystroke(keystroke);
self.progress_widget.set_progress(session.progress());
self.stats_widget.update_statistics(statistics);

// Show error message if needed
if keystroke.is_error() {
    let message = MessageBoxWidget::error("Typing error detected", vec![Button::ok()])
        .with_auto_dismiss(Duration::from_secs(2));
    self.show_message(message);
}
```

## Performance Characteristics

- **Rendering**: Incremental updates, only redraw changed areas
- **Memory**: <100 bytes per widget instance
- **Event Processing**: <5ms processing time, early exit when handled
- **Response Time**: <5ms from event to visual update

## Testing Framework

### Mock Implementations
```rust
pub mod testing {
    pub struct MockBuffer { content: Vec<Vec<Cell>>, width: u16, height: u16 }
    pub fn create_test_widget<T: Widget>(widget: T) -> TestWidget<T>;
    pub fn simulate_typing(widget: &mut CodeDisplayWidget, text: &str);
}
```

### Unit Test Patterns
```rust
#[test]
fn test_code_widget_typing_feedback() {
    let mut widget = CodeDisplayWidget::new("hello");
    simulate_typing(&mut widget, "he");
    
    // Verify correct character highlighting
    assert_eq!(widget.correct_chars(), 2);
    assert_eq!(widget.cursor_position(), 2);
}
```

## Extension Guidelines

### Creating New Widgets
1. Implement `Widget` trait with proper error handling
2. Add theme integration support for all colors
3. Implement relevant event handling
4. Define realistic size constraints
5. Add comprehensive tests with mock implementations

### Widget Enhancement
- Maintain backward compatibility
- Test performance impact
- Ensure theme consistency
- Follow accessibility guidelines
- Document new features

### Common Patterns
- **Builder Pattern**: Complex widget configuration
- **Observer Pattern**: Data binding and updates
- **Command Pattern**: Button actions and callbacks
- **State Pattern**: Widgets with multiple modes

Extension points: new widget types, enhanced layouts, custom styling options. See individual source files for detailed implementation patterns.