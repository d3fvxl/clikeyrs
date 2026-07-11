//! Configuration module for application settings

use crate::core::Language;
use std::path::PathBuf;
use std::time::Duration;

/// Main application configuration
#[derive(Debug, Clone)]
pub struct Config {
    /// Default session duration (None for unlimited)
    pub default_session_duration: Option<Duration>,
    /// UI configuration
    pub ui: UiConfig,
    /// Parsing configuration
    pub parsing: ParsingConfig,
    /// File management configuration
    pub files: FileConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_session_duration: Some(Duration::from_secs(10 * 60)), // 10 minutes
            ui: UiConfig::default(),
            parsing: ParsingConfig::default(),
            files: FileConfig::default(),
        }
    }
}

/// UI-related configuration
#[derive(Debug, Clone)]
pub struct UiConfig {
    /// Whether to use colors in the terminal
    pub use_colors: bool,
    /// Whether to show typing statistics in real-time
    pub show_realtime_stats: bool,
    /// Number of lines to display for context
    pub context_lines: usize,
    /// Whether to show line numbers
    pub show_line_numbers: bool,
    /// Terminal width (auto-detect if None)
    pub terminal_width: Option<usize>,
    /// Whether to use bold text for emphasis
    pub use_bold: bool,
    /// Character to use for cursor
    pub cursor_char: char,
    /// Colors for different elements
    pub colors: ColorConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            use_colors: true,
            show_realtime_stats: true,
            context_lines: 3,
            show_line_numbers: false,
            terminal_width: None,
            use_bold: true,
            cursor_char: '|',
            colors: ColorConfig::default(),
        }
    }
}

/// Color configuration for UI elements
#[derive(Debug, Clone)]
pub struct ColorConfig {
    /// Color for correct characters
    pub correct_char: u8,
    /// Color for incorrect characters
    pub error_char: u8,
    /// Color for current character position
    pub cursor: u8,
    /// Color for upcoming text
    pub upcoming: u8,
    /// Color for statistics
    pub stats: u8,
    /// Color for success messages
    pub success: u8,
    /// Color for error messages
    pub error: u8,
    /// Color for info messages
    pub info: u8,
}

impl Default for ColorConfig {
    fn default() -> Self {
        Self {
            correct_char: 2, // Green
            error_char: 1,   // Red
            cursor: 3,       // Yellow
            upcoming: 8,     // Bright black (gray)
            stats: 6,        // Cyan
            success: 10,     // Bright green
            error: 9,        // Bright red
            info: 12,        // Bright blue
        }
    }
}

/// Parsing-related configuration
#[derive(Debug, Clone)]
pub struct ParsingConfig {
    /// Whether to include comments in parsing
    pub include_comments: bool,
    /// Whether to include import statements
    pub include_imports: bool,
    /// Whether to extract token descriptions
    pub extract_descriptions: bool,
    /// Default minimum block size
    pub default_min_block_size: usize,
    /// Default maximum block size
    pub default_max_block_size: usize,
    /// Languages to support
    pub supported_languages: Vec<Language>,
}

impl Default for ParsingConfig {
    fn default() -> Self {
        Self {
            include_comments: true,
            include_imports: false,
            extract_descriptions: true,
            default_min_block_size: 15,
            default_max_block_size: 200,
            supported_languages: vec![
                Language::Rust,
                Language::Python,
                Language::JavaScript,
                Language::Go,
            ],
        }
    }
}

/// File management configuration
#[derive(Debug, Clone)]
pub struct FileConfig {
    /// Default directory to look for source files
    pub default_source_dir: Option<PathBuf>,
    /// File extensions to include when scanning directories
    pub included_extensions: Vec<String>,
    /// Maximum file size to parse (in bytes)
    pub max_file_size: usize,
    /// Whether to follow symbolic links
    pub follow_symlinks: bool,
    /// Directories to exclude when scanning
    pub excluded_directories: Vec<String>,
}

impl Default for FileConfig {
    fn default() -> Self {
        Self {
            default_source_dir: None,
            included_extensions: vec![
                "rs".to_string(),
                "py".to_string(),
                "js".to_string(),
                "go".to_string(),
            ],
            max_file_size: 1024 * 1024, // 1MB
            follow_symlinks: false,
            excluded_directories: vec![
                "target".to_string(),
                "node_modules".to_string(),
                ".git".to_string(),
                "__pycache__".to_string(),
                "venv".to_string(),
                ".vscode".to_string(),
                ".idea".to_string(),
            ],
        }
    }
}

impl Config {
    /// Create a beginner-friendly configuration
    pub fn beginner() -> Self {
        Self {
            ui: UiConfig {
                show_realtime_stats: true,
                context_lines: 2,
                ..Default::default()
            },
            parsing: ParsingConfig {
                include_comments: false,
                include_imports: false,
                default_max_block_size: 50,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// Create an advanced configuration
    pub fn advanced() -> Self {
        Self {
            ui: UiConfig {
                context_lines: 5,
                show_line_numbers: true,
                ..Default::default()
            },
            parsing: ParsingConfig {
                include_comments: true,
                include_imports: true,
                default_max_block_size: 200,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.ui.context_lines > 20 {
            return Err(ConfigError::InvalidValue(
                "context_lines cannot be greater than 20".to_string(),
            ));
        }

        if self.parsing.default_min_block_size > self.parsing.default_max_block_size {
            return Err(ConfigError::InvalidValue(
                "min_block_size cannot be greater than max_block_size".to_string(),
            ));
        }

        if self.files.max_file_size == 0 {
            return Err(ConfigError::InvalidValue(
                "max_file_size cannot be zero".to_string(),
            ));
        }

        if self.parsing.supported_languages.is_empty() {
            return Err(ConfigError::InvalidValue(
                "at least one language must be supported".to_string(),
            ));
        }

        Ok(())
    }

    /// Check if a language is supported
    pub fn supports_language(&self, language: Language) -> bool {
        self.parsing.supported_languages.contains(&language)
    }

    /// Check if a file extension should be included
    pub fn should_include_extension(&self, extension: &str) -> bool {
        self.files
            .included_extensions
            .contains(&extension.to_lowercase())
    }

    /// Check if a directory should be excluded
    pub fn should_exclude_directory(&self, dir_name: &str) -> bool {
        self.files
            .excluded_directories
            .contains(&dir_name.to_lowercase())
    }

    /// Get block size limits
    pub fn block_size_limits(&self) -> (usize, usize) {
        let base_min = self.parsing.default_min_block_size;
        let base_max = self.parsing.default_max_block_size;
        (base_min, base_max)
    }
}

/// Configuration errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// Invalid configuration value
    InvalidValue(String),
    /// Missing required configuration
    MissingValue(String),
    /// IO error reading configuration
    IoError(String),
    /// Parse error in configuration file
    ParseError(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::InvalidValue(msg) => write!(f, "Invalid configuration value: {}", msg),
            ConfigError::MissingValue(msg) => write!(f, "Missing configuration value: {}", msg),
            ConfigError::IoError(msg) => write!(f, "Configuration IO error: {}", msg),
            ConfigError::ParseError(msg) => write!(f, "Configuration parse error: {}", msg),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Result type for configuration operations
pub type ConfigResult<T> = Result<T, ConfigError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.ui.use_colors);
        assert!(config.parsing.include_comments);
        assert_eq!(config.files.max_file_size, 1024 * 1024);
    }

    #[test]
    fn test_config_validation() {
        let mut config = Config::default();
        assert!(config.validate().is_ok());

        // Test invalid context lines
        config.ui.context_lines = 25;
        assert!(config.validate().is_err());

        // Reset and test invalid block sizes
        config = Config::default();
        config.parsing.default_min_block_size = 200;
        config.parsing.default_max_block_size = 100;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_language_support() {
        let config = Config::default();
        assert!(config.supports_language(Language::Rust));
        assert!(config.supports_language(Language::Python));
    }

    #[test]
    fn test_file_extension_filtering() {
        let config = Config::default();
        assert!(config.should_include_extension("rs"));
        assert!(config.should_include_extension("py"));
        assert!(!config.should_include_extension("txt"));
    }

    #[test]
    fn test_directory_exclusion() {
        let config = Config::default();
        assert!(config.should_exclude_directory("target"));
        assert!(config.should_exclude_directory("node_modules"));
        assert!(!config.should_exclude_directory("src"));
    }

    #[test]
    fn test_block_size_limits() {
        let config = Config::default();
        let (min, max) = config.block_size_limits();
        assert!(min <= max);
        assert_eq!(min, config.parsing.default_min_block_size);
        assert_eq!(max, config.parsing.default_max_block_size);
    }

    #[test]
    fn test_beginner_config() {
        let config = Config::beginner();
        assert!(config.ui.show_realtime_stats);
        assert_eq!(config.ui.context_lines, 2);
        assert!(!config.parsing.include_comments);
        assert!(!config.parsing.include_imports);
        assert_eq!(config.parsing.default_max_block_size, 50);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_advanced_config() {
        let config = Config::advanced();
        assert_eq!(config.ui.context_lines, 5);
        assert!(config.ui.show_line_numbers);
        assert!(config.parsing.include_comments);
        assert!(config.parsing.include_imports);
        assert_eq!(config.parsing.default_max_block_size, 200);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validation_zero_max_file_size() {
        let mut config = Config::default();
        config.files.max_file_size = 0;
        assert_eq!(
            config.validate(),
            Err(ConfigError::InvalidValue(
                "max_file_size cannot be zero".to_string()
            ))
        );
    }

    #[test]
    fn test_validation_no_supported_languages() {
        let mut config = Config::default();
        config.parsing.supported_languages.clear();
        assert_eq!(
            config.validate(),
            Err(ConfigError::InvalidValue(
                "at least one language must be supported".to_string()
            ))
        );
    }

    #[test]
    fn test_validation_error_messages() {
        let mut config = Config::default();
        config.ui.context_lines = 25;
        assert_eq!(
            config.validate(),
            Err(ConfigError::InvalidValue(
                "context_lines cannot be greater than 20".to_string()
            ))
        );

        config = Config::default();
        config.parsing.default_min_block_size = 300;
        assert_eq!(
            config.validate(),
            Err(ConfigError::InvalidValue(
                "min_block_size cannot be greater than max_block_size".to_string()
            ))
        );
    }

    #[test]
    fn test_default_ui_config() {
        let ui = UiConfig::default();
        assert!(ui.use_colors);
        assert!(ui.show_realtime_stats);
        assert_eq!(ui.context_lines, 3);
        assert!(!ui.show_line_numbers);
        assert_eq!(ui.terminal_width, None);
        assert!(ui.use_bold);
        assert_eq!(ui.cursor_char, '|');
    }

    #[test]
    fn test_default_color_config() {
        let colors = ColorConfig::default();
        assert_eq!(colors.correct_char, 2);
        assert_eq!(colors.error_char, 1);
        assert_eq!(colors.cursor, 3);
        assert_eq!(colors.upcoming, 8);
        assert_eq!(colors.stats, 6);
        assert_eq!(colors.success, 10);
        assert_eq!(colors.error, 9);
        assert_eq!(colors.info, 12);
    }

    #[test]
    fn test_default_file_config() {
        let files = FileConfig::default();
        assert_eq!(files.default_source_dir, None);
        assert!(!files.follow_symlinks);
        assert!(files.included_extensions.contains(&"go".to_string()));
        assert!(files
            .excluded_directories
            .contains(&"__pycache__".to_string()));
    }

    #[test]
    fn test_default_session_duration() {
        let config = Config::default();
        assert_eq!(
            config.default_session_duration,
            Some(Duration::from_secs(600))
        );
    }

    #[test]
    fn test_extension_filtering_case_insensitive() {
        let config = Config::default();
        assert!(config.should_include_extension("RS"));
        assert!(config.should_include_extension("Py"));
    }

    #[test]
    fn test_supports_language_all_defaults() {
        let config = Config::default();
        assert!(config.supports_language(Language::JavaScript));
        assert!(config.supports_language(Language::Go));

        let mut restricted = Config::default();
        restricted.parsing.supported_languages = vec![Language::Rust];
        assert!(restricted.supports_language(Language::Rust));
        assert!(!restricted.supports_language(Language::Python));
    }

    #[test]
    fn test_config_error_display() {
        assert_eq!(
            ConfigError::InvalidValue("bad".to_string()).to_string(),
            "Invalid configuration value: bad"
        );
        assert_eq!(
            ConfigError::MissingValue("field".to_string()).to_string(),
            "Missing configuration value: field"
        );
        assert_eq!(
            ConfigError::IoError("no access".to_string()).to_string(),
            "Configuration IO error: no access"
        );
        assert_eq!(
            ConfigError::ParseError("bad syntax".to_string()).to_string(),
            "Configuration parse error: bad syntax"
        );
    }

    #[test]
    fn test_config_error_trait_implementation() {
        let err = ConfigError::MissingValue("theme".to_string());
        let dyn_err: &dyn std::error::Error = &err;
        assert!(dyn_err.source().is_none());
        assert_eq!(dyn_err.to_string(), "Missing configuration value: theme");
    }

    #[test]
    fn test_config_result_type() {
        fn succeeds() -> ConfigResult<u8> {
            Ok(7)
        }

        fn fails() -> ConfigResult<u8> {
            Err(ConfigError::ParseError("oops".to_string()))
        }

        assert_eq!(succeeds(), Ok(7));
        assert_eq!(fails(), Err(ConfigError::ParseError("oops".to_string())));
    }
}
