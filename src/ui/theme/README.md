# Theme System - UI Styling and Accessibility

## AI Agent Context

Theming system for Clikeyrs UI providing consistent styling, accessibility support, and visual customization. Follows simplified approach with essential themes while maintaining professional appearance.

## File Structure

- `mod.rs`: Theme management and provider trait
- `colors.rs`: Color definitions and semantic mapping
- `presets.rs`: Built-in theme implementations

## Theme Architecture

### Core Structure
```rust
pub struct Theme {
    pub metadata: ThemeMetadata,
    pub colors: ColorPalette,
    pub typography: Typography,
    pub components: ComponentStyles,
}
```

**Design**: Semantic colors, component styling, accessibility first, terminal compatibility

### Color System
```rust
pub struct ColorPalette {
    // Semantic colors
    pub success: Color,      // Green - successful operations
    pub error: Color,        // Red - errors and mistakes
    pub warning: Color,      // Yellow - warnings
    pub info: Color,         // Blue - informational
    
    // Base UI colors
    pub background: Color,   // Main background
    pub foreground: Color,   // Primary text
    pub cursor: Color,       // Current position
    pub highlight: Color,    // Selected elements
}
```

## Built-in Themes

### 1. Dark Theme (Default)
- Low eye strain with dark background
- Blue accents for professional appearance
- High readability with optimized contrast
- Code-friendly colors

### 2. Light Theme
- Bright environment friendly
- Clean aesthetics for daylight use
- Reduced glare with soft backgrounds
- Print-friendly colors

### 3. High Contrast Theme
- Accessibility focused (WCAG AAA)
- Maximum contrast ratios
- Vision impairment support
- Works on all terminal types

## Features

### Accessibility
- **Color Contrast**: WCAG AA/AAA compliance
- **Colorblind Support**: Pattern and brightness differentiation
- **Terminal Compatibility**: 256/16/8-color fallbacks
- **Motion Sensitivity**: Reduced animation options

### Performance
- **Theme Caching**: Pre-computed color values
- **Style Caching**: Reuse computed styles
- **Memory Efficient**: Shared theme instances
- **Fast Switching**: <1ms theme change

### Component Integration
```rust
pub trait Themeable {
    fn apply_theme(&mut self, theme: &Theme);
    fn theme_changed(&mut self, new_theme: &Theme);
}
```

## Usage Examples

### Theme Selection
```rust
let mut theme_manager = ThemeManager::new();
theme_manager.switch_theme("high-contrast")?;
widget.apply_theme(theme_manager.current_theme());
```

### Custom Theme
```rust
let custom = Theme::builder()
    .name("Custom Dark")
    .background(Color::Rgb(15, 20, 35))
    .success(Color::Rgb(100, 255, 150))
    .build();
```

## Extension Guidelines

### Adding New Themes
1. Create theme definition using builder pattern
2. Test accessibility and contrast ratios
3. Validate on different terminal types
4. Register with theme manager
5. Document characteristics

### Color Scheme Requirements
- Maintain semantic consistency
- Provide fallback options for limited terminals
- Verify contrast ratios meet accessibility standards
- Test with colorblind simulation tools

Extension points: custom color schemes, accessibility enhancements, terminal-specific optimizations. See source files for implementation details.