//! Layout manager for responsive terminal UI layouts
//!
//! Provides layout calculations and responsive design management
//! for different terminal sizes and content requirements.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Layout manager for calculating UI layouts
#[derive(Debug, Clone)]
pub struct LayoutManager {
    /// Minimum terminal width required
    min_width: u16,
    /// Minimum terminal height required
    min_height: u16,
    /// Current layout configuration
    current_layout: Option<AppLayout>,
}

/// Application layout structure
#[derive(Debug, Clone)]
pub struct AppLayout {
    /// Title/header area
    pub header: Rect,
    /// Main content area
    pub content: Rect,
    /// Progress indicator area
    pub progress: Rect,
    /// Statistics panel area
    pub stats: Rect,
    /// Footer/help area
    pub footer: Rect,
    /// Available total area
    pub total: Rect,
}

/// Layout style variants
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayoutStyle {
    /// Compact layout for small terminals
    Compact,
    /// Standard layout for normal terminals
    Standard,
    /// Detailed layout for large terminals
    Detailed,
}

impl LayoutManager {
    /// Create a new layout manager
    pub fn new() -> Self {
        Self {
            min_width: 40,
            min_height: 10,
            current_layout: None,
        }
    }

    /// Set minimum terminal dimensions
    pub fn set_minimum_size(&mut self, width: u16, height: u16) -> &mut Self {
        self.min_width = width;
        self.min_height = height;
        self
    }

    /// Calculate layout for given terminal area
    pub fn calculate_layout(&mut self, area: Rect) -> Result<&AppLayout, LayoutError> {
        // Check minimum size requirements
        if area.width < self.min_width || area.height < self.min_height {
            return Err(LayoutError::InsufficientSpace {
                available: (area.width, area.height),
                required: (self.min_width, self.min_height),
            });
        }

        let layout_style = self.determine_layout_style(area);
        let layout = self.create_layout(area, layout_style);
        self.current_layout = Some(layout);

        // Safe access - we just set it above
        self.current_layout
            .as_ref()
            .ok_or(LayoutError::InvalidConfiguration)
    }

    /// Get the current layout
    pub fn current_layout(&self) -> Option<&AppLayout> {
        self.current_layout.as_ref()
    }

    /// Determine the best layout style for the given area
    fn determine_layout_style(&self, area: Rect) -> LayoutStyle {
        if area.height >= 30 && area.width >= 100 {
            LayoutStyle::Detailed
        } else if area.height >= 20 && area.width >= 60 {
            LayoutStyle::Standard
        } else {
            LayoutStyle::Compact
        }
    }

    /// Create layout based on style and area
    fn create_layout(&self, area: Rect, style: LayoutStyle) -> AppLayout {
        match style {
            LayoutStyle::Compact => self.create_compact_layout(area),
            LayoutStyle::Standard => self.create_standard_layout(area),
            LayoutStyle::Detailed => self.create_detailed_layout(area),
        }
    }

    /// Create compact layout for small terminals
    fn create_compact_layout(&self, area: Rect) -> AppLayout {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(3),    // Content (minimal)
                Constraint::Length(1), // Progress
                Constraint::Length(2), // Stats (compact)
                Constraint::Length(2), // Footer
            ])
            .split(area);

        // Bounds check for chunks
        if chunks.len() < 5 {
            // Emergency fallback - use the available area
            let fallback_content = Rect {
                x: area.x,
                y: area.y + 1,
                width: area.width,
                height: area.height.saturating_sub(2),
            };
            return AppLayout {
                header: Rect {
                    x: area.x,
                    y: area.y,
                    width: area.width,
                    height: 1,
                },
                content: fallback_content,
                progress: Rect {
                    x: area.x,
                    y: area.y + area.height - 1,
                    width: area.width,
                    height: 0,
                },
                stats: Rect {
                    x: area.x,
                    y: area.y + area.height - 1,
                    width: area.width,
                    height: 0,
                },
                footer: Rect {
                    x: area.x,
                    y: area.y + area.height - 1,
                    width: area.width,
                    height: 1,
                },
                total: area,
            };
        }

        AppLayout {
            header: chunks[0],
            content: chunks[1],
            progress: chunks[2],
            stats: chunks[3],
            footer: chunks[4],
            total: area,
        }
    }

    /// Create standard layout for normal terminals
    fn create_standard_layout(&self, area: Rect) -> AppLayout {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(8),    // Content
                Constraint::Length(1), // Progress
                Constraint::Length(5), // Stats
                Constraint::Length(3), // Footer
            ])
            .split(area);

        // Ensure we have enough chunks
        let chunks_len = chunks.len();
        if chunks_len < 5 {
            // Fallback to minimal layout
            return self.create_compact_layout(area);
        }

        AppLayout {
            header: chunks[0],
            content: chunks[1],
            progress: chunks[2],
            stats: chunks[3],
            footer: chunks[4],
            total: area,
        }
    }

    /// Create detailed layout for large terminals
    fn create_detailed_layout(&self, area: Rect) -> AppLayout {
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(12),   // Main content area
                Constraint::Length(3), // Footer
            ])
            .split(area);

        // Bounds check for main chunks
        if main_chunks.len() < 3 {
            return self.create_standard_layout(area);
        }

        // Split main content area
        let content_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(70), // Code content
                Constraint::Percentage(30), // Stats sidebar
            ])
            .split(main_chunks[1]);

        // Bounds check for content chunks
        if content_chunks.len() < 2 {
            return self.create_standard_layout(area);
        }

        // Split code area for progress
        let code_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(8),    // Code
                Constraint::Length(1), // Progress
            ])
            .split(content_chunks[0]);

        // Bounds check for code chunks
        if code_chunks.len() < 2 {
            return self.create_standard_layout(area);
        }

        AppLayout {
            header: main_chunks[0],
            content: code_chunks[0],
            progress: code_chunks[1],
            stats: content_chunks[1],
            footer: main_chunks[2],
            total: area,
        }
    }

    /// Check if current layout is valid
    pub fn is_layout_valid(&self) -> bool {
        if let Some(layout) = &self.current_layout {
            layout.content.height >= 3 && layout.content.width >= 20 && layout.stats.height >= 2
        } else {
            false
        }
    }

    /// Get layout statistics
    pub fn layout_stats(&self) -> Option<LayoutStats> {
        self.current_layout.as_ref().map(|layout| LayoutStats {
            total_area: layout.total.area(),
            content_area: layout.content.area(),
            header_height: layout.header.height,
            footer_height: layout.footer.height,
            stats_area: layout.stats.area(),
            content_ratio: layout.content.area() as f64 / layout.total.area() as f64,
        })
    }
}

impl Default for LayoutManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Layout statistics for analysis
#[derive(Debug, Clone)]
pub struct LayoutStats {
    pub total_area: u32,
    pub content_area: u32,
    pub header_height: u16,
    pub footer_height: u16,
    pub stats_area: u32,
    pub content_ratio: f64,
}

/// Layout calculation errors
#[derive(Debug, Clone, thiserror::Error)]
pub enum LayoutError {
    #[error("Insufficient terminal space: available {available:?}, required {required:?}")]
    InsufficientSpace {
        available: (u16, u16),
        required: (u16, u16),
    },
    #[error("Invalid layout configuration")]
    InvalidConfiguration,
}

impl AppLayout {
    /// Check if layout has sufficient content space
    pub fn has_sufficient_content_space(&self) -> bool {
        self.content.width >= 20 && self.content.height >= 3
    }

    /// Get content area as percentage of total
    pub fn content_percentage(&self) -> f64 {
        if self.total.area() > 0 {
            self.content.area() as f64 / self.total.area() as f64 * 100.0
        } else {
            0.0
        }
    }

    /// Get available lines for code display
    pub fn available_code_lines(&self) -> u16 {
        self.content.height.saturating_sub(2) // Account for borders
    }

    /// Get available characters per line
    pub fn available_chars_per_line(&self) -> u16 {
        self.content.width.saturating_sub(4) // Account for borders and padding
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layout_manager_creation() {
        let manager = LayoutManager::new();
        assert_eq!(manager.min_width, 40);
        assert_eq!(manager.min_height, 10);
        assert!(manager.current_layout.is_none());
    }

    #[test]
    fn test_minimum_size_setting() {
        let mut manager = LayoutManager::new();
        manager.set_minimum_size(50, 15);
        assert_eq!(manager.min_width, 50);
        assert_eq!(manager.min_height, 15);
    }

    #[test]
    fn test_insufficient_space_error() {
        let mut manager = LayoutManager::new();
        let small_area = Rect::new(0, 0, 20, 5);

        let result = manager.calculate_layout(small_area);
        assert!(result.is_err());

        if let Err(LayoutError::InsufficientSpace {
            available,
            required,
        }) = result
        {
            assert_eq!(available, (20, 5));
            assert_eq!(required, (40, 10));
        } else {
            panic!("Expected InsufficientSpace error");
        }
    }

    #[test]
    fn test_compact_layout() {
        let mut manager = LayoutManager::new();
        let area = Rect::new(0, 0, 50, 12);

        let layout = manager.calculate_layout(area).unwrap();
        assert_eq!(layout.total, area);
        assert!(layout.has_sufficient_content_space());
        assert_eq!(layout.header.height, 3);
        assert_eq!(layout.footer.height, 2);
    }

    #[test]
    fn test_standard_layout() {
        let mut manager = LayoutManager::new();
        let area = Rect::new(0, 0, 80, 24);

        let layout = manager.calculate_layout(area).unwrap();
        assert_eq!(layout.header.height, 3);
        assert_eq!(layout.stats.height, 5);
        assert_eq!(layout.footer.height, 3);
        assert!(layout.content.height >= 8);
    }

    #[test]
    fn test_detailed_layout() {
        let mut manager = LayoutManager::new();
        let area = Rect::new(0, 0, 120, 35);

        let layout = manager.calculate_layout(area).unwrap();
        assert!(layout.content.height >= 12);
        assert!(layout.stats.width > 0);
        // In detailed layout, stats should be on the side
        assert_eq!(layout.stats.y, layout.content.y);
    }

    #[test]
    fn test_layout_style_determination() {
        let manager = LayoutManager::new();

        let small_area = Rect::new(0, 0, 50, 15);
        assert_eq!(
            manager.determine_layout_style(small_area),
            LayoutStyle::Compact
        );

        let medium_area = Rect::new(0, 0, 80, 25);
        assert_eq!(
            manager.determine_layout_style(medium_area),
            LayoutStyle::Standard
        );

        let large_area = Rect::new(0, 0, 120, 35);
        assert_eq!(
            manager.determine_layout_style(large_area),
            LayoutStyle::Detailed
        );
    }

    #[test]
    fn test_layout_validation() {
        let mut manager = LayoutManager::new();
        assert!(!manager.is_layout_valid()); // No layout yet

        let area = Rect::new(0, 0, 80, 24);
        manager.calculate_layout(area).unwrap();
        assert!(manager.is_layout_valid());
    }

    #[test]
    fn test_layout_stats() {
        let mut manager = LayoutManager::new();
        let area = Rect::new(0, 0, 80, 24);

        manager.calculate_layout(area).unwrap();
        let stats = manager.layout_stats().unwrap();

        assert_eq!(stats.total_area, 80 * 24);
        assert!(stats.content_area > 0);
        assert!(stats.content_ratio > 0.0 && stats.content_ratio <= 1.0);
    }

    #[test]
    fn test_app_layout_methods() {
        let mut manager = LayoutManager::new();
        let area = Rect::new(0, 0, 80, 24);

        let layout = manager.calculate_layout(area).unwrap();

        assert!(layout.has_sufficient_content_space());
        assert!(layout.content_percentage() > 0.0);
        assert!(layout.available_code_lines() > 0);
        assert!(layout.available_chars_per_line() > 0);
    }
}
