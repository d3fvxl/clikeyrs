//! Clikeyrs - A Keyboard Trainer for Programmers
//!
//! Main application entry point that handles command-line arguments,
//! initializes the application, and starts the training session.

use clikeyrs::{
    core::{AstBlock, Language},
    dictionary::SessionConfig,
    formatters,
    parsers::{AstParser, ParseConfig, ParserFactory},
    ui::Trainer,
    Config, Dictionary, Result, TerminalTrainer,
};
use std::env;
use std::path::Path;
use std::process;

/// Command-line arguments
#[derive(Debug)]
struct Args {
    /// Input file path
    file_path: String,

    /// Debug mode
    debug: bool,
    /// Verbose debug mode (show more details)
    debug_verbose: bool,
    /// Maximum session time in minutes
    max_time: Option<u32>,
    /// Include comments
    include_comments: bool,
    /// Include imports
    include_imports: bool,
    /// Random seed for shuffle (optional, generates random if not provided)
    seed: Option<u64>,
}

impl Args {
    /// Parse command-line arguments
    fn parse() -> Result<Self> {
        let args: Vec<String> = env::args().collect();

        if args.len() < 2 {
            print_usage(&args[0]);
            process::exit(1);
        }

        let mut file_path = None;

        let mut debug = false;
        let mut debug_verbose = false;
        let mut max_time = None;
        let mut include_comments = true;
        let mut include_imports = false;
        let mut seed = None;

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--help" | "-h" => {
                    print_help(&args[0]);
                    process::exit(0);
                }
                "--debug" | "-d" => {
                    debug = true;
                }
                "--debug-verbose" | "-dv" => {
                    debug = true;
                    debug_verbose = true;
                }

                "--time" | "-t" => {
                    i += 1;
                    if i >= args.len() {
                        return Err(clikeyrs::Error::Config("Missing time value".to_string()));
                    }
                    max_time =
                        Some(args[i].parse().map_err(|_| {
                            clikeyrs::Error::Config("Invalid time value".to_string())
                        })?);
                }
                "--no-comments" => {
                    include_comments = false;
                }
                "--include-imports" => {
                    include_imports = true;
                }
                "--seed" | "-s" => {
                    i += 1;
                    if i >= args.len() {
                        return Err(clikeyrs::Error::Config("Missing seed value".to_string()));
                    }
                    seed =
                        Some(args[i].parse().map_err(|_| {
                            clikeyrs::Error::Config("Invalid seed value".to_string())
                        })?);
                }
                _ => {
                    if args[i].starts_with('-') {
                        return Err(clikeyrs::Error::Config(format!(
                            "Unknown option: {}",
                            args[i]
                        )));
                    }
                    if file_path.is_none() {
                        file_path = Some(args[i].clone());
                    } else {
                        return Err(clikeyrs::Error::Config(
                            "Multiple file paths provided".to_string(),
                        ));
                    }
                }
            }
            i += 1;
        }

        let file_path = file_path
            .ok_or_else(|| clikeyrs::Error::Config("No file path provided".to_string()))?;

        Ok(Args {
            file_path,
            debug,
            debug_verbose,
            max_time,
            include_comments,
            include_imports,
            seed,
        })
    }
}

fn print_usage(program_name: &str) {
    println!("Usage: {} <file> [OPTIONS]", program_name);
    println!();
    println!("Try '{} --help' for more information.", program_name);
}

fn print_help(program_name: &str) {
    println!("Clikeyrs - A Keyboard Trainer for Programmers");
    println!();
    println!("USAGE:");
    println!("    {} <file> [OPTIONS]", program_name);
    println!();
    println!("ARGUMENTS:");
    println!("    <file>    Path to the source code file to practice with");
    println!();
    println!("OPTIONS:");
    println!("    -h, --help              Show this help message");
    println!("    -d, --debug             Enable debug mode (show parsing details)");
    println!("    -dv, --debug-verbose    Enable verbose debug mode (show full blocks)");
    println!("    -t, --time <MINUTES>    Set maximum session time in minutes");
    println!("    -s, --seed <NUMBER>     Set random seed for reproducible shuffle");
    println!("    --no-comments           Exclude comment blocks from training");
    println!("    --include-imports       Include import/use statements in training");
    println!();
    println!("EXAMPLES:");
    println!("    {} src/main.rs", program_name);
    println!("    {} script.py --time 15", program_name);
    println!("    {} app.js --time 15 --no-comments", program_name);
    println!("    {} main.go --debug", program_name);
    println!("    {} lib.rs --debug-verbose", program_name);
    println!();
    println!("SUPPORTED LANGUAGES:");
    println!("    - Rust (.rs)");
    println!("    - Python (.py)");
    println!("    - JavaScript (.js)");
    println!("    - Go (.go)");
}

fn main() {
    // Parse command-line arguments
    let args = match Args::parse() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("❌ Error: {}", e);
            process::exit(1);
        }
    };

    // Check if file exists
    if !Path::new(&args.file_path).exists() {
        eprintln!("❌ File not found: {}", args.file_path);
        process::exit(1);
    }

    // Create configuration
    let config = Config::default();

    // Validate configuration
    if let Err(e) = config.validate() {
        eprintln!("❌ Configuration error: {}", e);
        process::exit(1);
    }

    // New pipeline: AST → Format → Dictionary
    println!("📖 Parsing and formatting file: {}", args.file_path);

    // Detect language from file extension
    let extension = std::path::Path::new(&args.file_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");

    let language = match Language::from_extension(extension) {
        Some(lang) => lang,
        None => {
            eprintln!("❌ Unsupported file extension: {}", extension);
            process::exit(1);
        }
    };

    // Step 1: Extract AST blocks
    let ast_parser = match ParserFactory::create_ast_parser(language) {
        Ok(parser) => parser,
        Err(e) => {
            eprintln!("❌ No AST parser available for {}: {}", language.name(), e);
            // Fallback to old pipeline
            let parse_config = ParseConfig {
                include_comments: args.include_comments,
                include_imports: args.include_imports,
                extract_descriptions: !args.debug,
                ..ParseConfig::new()
            };

            let parse_result = match clikeyrs::parsers::parse_file(&args.file_path, parse_config) {
                Ok(result) => result,
                Err(e) => {
                    eprintln!("❌ Failed to parse file: {}", e);
                    process::exit(1);
                }
            };

            let dictionary = Dictionary::from_parse_result(parse_result, args.file_path.clone());

            if args.debug {
                print_debug_info(&dictionary);
                return;
            }

            let stats = dictionary.stats();
            if !stats.has_sufficient_content() {
                eprintln!("❌ Insufficient content for training.");
                process::exit(1);
            }

            run_training_session(dictionary, args.max_time);
            return;
        }
    };

    // Read the source file
    let source = match std::fs::read_to_string(&args.file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("❌ Failed to read file: {}", e);
            process::exit(1);
        }
    };

    // Extract AST blocks
    let ast_blocks = match AstParser::parse_source(&ast_parser, &source) {
        Ok(blocks) => blocks,
        Err(e) => {
            eprintln!("❌ Failed to extract AST blocks: {}", e);
            process::exit(1);
        }
    };

    // Step 2: Format blocks
    let formatter = formatters::create_formatter(language);
    let formatted_blocks = match formatter.format_blocks(&ast_blocks) {
        Ok(blocks) => blocks,
        Err(e) => {
            eprintln!("❌ Failed to format blocks: {}", e);
            process::exit(1);
        }
    };

    // Step 3: Create dictionary from formatted blocks
    let dictionary = Dictionary::from_formatted_blocks(formatted_blocks.clone(), language);

    if args.debug {
        print_debug_info_detailed(
            &ast_blocks,
            &formatted_blocks,
            &dictionary,
            language,
            args.debug_verbose,
        );
        return;
    }

    // Check if we have enough content
    let stats = dictionary.stats();
    if !stats.has_sufficient_content() {
        eprintln!("❌ Insufficient content for training.");
        eprintln!(
            "   Found {} blocks with {} characters.",
            stats.total_blocks, stats.total_characters
        );
        eprintln!("   Try a different file or add more content.");
        process::exit(1);
    }

    // Create session configuration
    let mut session_config = SessionConfig::default();

    // Apply CLI arguments
    if let Some(minutes) = args.max_time {
        session_config =
            session_config.with_duration(std::time::Duration::from_secs(minutes as u64 * 60));
    }

    if let Some(seed) = args.seed {
        session_config = session_config.with_seed(seed);
        eprintln!("🎲 Using seed: {} (reproducible session)", seed);
    } else {
        eprintln!("🎲 Using random seed (unique session)");
    }

    // Print session info
    print_session_info(&stats, &session_config);

    // Run the training session
    run_training_session(dictionary, args.max_time);
}

fn print_debug_info(dictionary: &Dictionary) {
    let stats = dictionary.stats();

    println!("\n🔍 DEBUG MODE - Legacy Parser Results (AST not available)");
    println!("═══════════════════════════════════════════════════════");
    println!("Language: {}", stats.language.name());
    println!("Parser: Legacy/Fallback");
    println!("Total blocks: {}", stats.total_blocks);
    println!("Total characters: {}", stats.total_characters);
    println!("Average block size: {}", stats.average_block_size);

    println!("\nBlock type distribution:");
    println!("  Functions: {}", stats.block_type_distribution.functions);
    println!("  Types: {}", stats.block_type_distribution.types);
    println!(
        "  Expressions: {}",
        stats.block_type_distribution.expressions
    );
    println!("  Other: {}", stats.block_type_distribution.other);

    println!("\n📝 Block Details (showing first 10):");
    println!("─────────────────────────────────────────");
    for (i, block) in dictionary.blocks().iter().take(10).enumerate() {
        println!("\n🔸 Block {} - {}", i + 1, block.block_type);
        println!("   Characters: {}", block.char_count());

        let content = block.text_content();
        let lines: Vec<&str> = content.lines().collect();

        println!("   Complete Content:");
        for line in lines {
            println!("   │ {}", line);
        }

        if content.trim().is_empty() {
            println!("   └─ ⚠️  Empty block detected");
        } else if content.len() < 10 {
            println!("   └─ 📏 Very small block");
        } else if content.len() > 200 {
            println!("   └─ 📐 Large block");
        } else {
            println!("   └─ ✅ Good size block");
        }
    }

    if dictionary.blocks().len() > 10 {
        println!("\n... and {} more blocks", dictionary.blocks().len() - 10);
    }

    println!("\n📈 Quality Assessment:");
    let empty_blocks = dictionary
        .blocks()
        .iter()
        .filter(|b| b.text_content().trim().is_empty())
        .count();
    if empty_blocks > 0 {
        println!("  ⚠️  {} empty blocks detected", empty_blocks);
    }

    let tiny_blocks = dictionary
        .blocks()
        .iter()
        .filter(|b| b.char_count() < 10)
        .count();
    if tiny_blocks > 0 {
        println!("  📏 {} very small blocks (< 10 chars)", tiny_blocks);
    }

    let large_blocks = dictionary
        .blocks()
        .iter()
        .filter(|b| b.char_count() > 200)
        .count();
    if large_blocks > 0 {
        println!("  📐 {} large blocks (> 200 chars)", large_blocks);
    }

    if stats.has_sufficient_content() {
        println!("  ✅ Dictionary has sufficient content for training");
    } else {
        println!("  ❌ Dictionary lacks sufficient content for training");
    }

    println!("\n💡 Debug Tips:");
    println!("  • Legacy parser provides basic block extraction");
    println!("  • For better parsing, use files with AST support (e.g., .rs)");
    println!("  • Check block quality and sizes for training suitability");
}

fn print_debug_info_detailed(
    ast_blocks: &[AstBlock],
    formatted_blocks: &[String],
    dictionary: &Dictionary,
    language: Language,
    verbose: bool,
) {
    let _stats = dictionary.stats();

    println!("\n🔍 DEBUG MODE - Code Block Extraction & Formatting");
    println!("═══════════════════════════════════════════════════");
    println!(
        "Language: {} | Parser: AST | Formatter: {}",
        language.name(),
        if language == Language::Rust {
            "prettyplease"
        } else {
            "fallback"
        }
    );
    println!(
        "Extracted: {} blocks | Formatted: {} blocks | Success: {:.0}%",
        ast_blocks.len(),
        formatted_blocks.len(),
        (formatted_blocks.len() as f64 / ast_blocks.len() as f64) * 100.0
    );

    println!("\n📋 Extracted Code Blocks:");
    println!("─────────────────────────");

    let max_display = if verbose {
        ast_blocks.len()
    } else {
        5.min(ast_blocks.len())
    };
    for (i, ast_block) in ast_blocks.iter().enumerate().take(max_display) {
        let formatted = formatted_blocks.get(i);

        println!(
            "\n{:2}. {} | Lines {}-{} | {} chars",
            i + 1,
            ast_block.block_type,
            ast_block.start_line,
            ast_block.end_line,
            ast_block.char_count()
        );

        println!("    ┌─ Original Source:");
        for line in ast_block.source_text.lines() {
            println!("    │ {}", line);
        }

        // Show formatting result
        if let Some(formatted_text) = formatted {
            let formatting_changed = ast_block.source_text.trim() != formatted_text.trim();
            if formatting_changed {
                println!("    ├─ Formatted Output:");
                for line in formatted_text.lines() {
                    println!("    │ {}", line);
                }
                println!("    └─ ✨ Formatting applied");
            } else {
                println!("    └─ ⚪ No formatting needed");
            }
        } else {
            println!("    └─ ❌ Formatting failed");
        }
    }

    if !verbose && ast_blocks.len() > max_display {
        println!("\n... and {} more blocks", ast_blocks.len() - max_display);
    }

    // Summary statistics
    let empty_blocks = ast_blocks.iter().filter(|b| b.is_empty()).count();
    let tiny_blocks = ast_blocks.iter().filter(|b| b.char_count() < 20).count();
    let large_blocks = ast_blocks.iter().filter(|b| b.char_count() > 200).count();

    println!(
        "\n📊 Block Quality: {} total, {} tiny (<20 chars), {} large (>200 chars), {} empty",
        ast_blocks.len(),
        tiny_blocks,
        large_blocks,
        empty_blocks
    );

    if verbose {
        println!(
            "\nShowing all {} blocks with complete content",
            ast_blocks.len()
        );
    } else {
        println!(
            "\nShowing first {} blocks. Use --debug-verbose to see all {} blocks",
            max_display,
            ast_blocks.len()
        );
    }
}

fn print_session_info(stats: &clikeyrs::dictionary::DictionaryStats, config: &SessionConfig) {
    println!("\n📊 Training Session Info");
    println!("═══════════════════════════════════");
    println!("Language: {}", stats.language.name());

    println!("Available blocks: {}", stats.total_blocks);
    println!(
        "Estimated time: {:.1} minutes",
        stats.estimated_typing_time()
    );

    if let Some(duration) = config.max_duration {
        println!("Session limit: {} minutes", duration.as_secs() / 60);
    }

    if let Some(limit) = config.block_limit {
        println!("Block limit: {}", limit);
    }

    println!("Target accuracy: {:.1}%", config.target_accuracy);
    println!("Target WPM: {:.1}", config.target_wpm);
}

fn print_session_summary(summary: &clikeyrs::dictionary::types::SessionSummary) {
    println!("\n🏁 Session Complete!");
    println!("═══════════════════════════════════");

    match summary.state {
        clikeyrs::dictionary::types::SessionState::Completed => {
            println!("✅ Session completed successfully!");
        }
        clikeyrs::dictionary::types::SessionState::Stopped => {
            println!("⏹️  Session stopped by user");
        }
        _ => {
            println!("Session ended: {:?}", summary.state);
        }
    }

    println!("\nResults:");
    println!("  Blocks completed: {}", summary.total_blocks_attempted);
    println!(
        "  Total time: {:.1} minutes",
        summary.elapsed_time.as_secs_f64() / 60.0
    );
    println!(
        "  Average result: {} {}",
        summary.average_result.emoji(),
        summary.average_result.message()
    );
    println!("  Success rate: {:.1}%", summary.success_rate());

    if let Some(stats) = &summary.overall_stats {
        println!("\nOverall Statistics:");
        println!("  WPM: {:.1}", stats.words_per_minute);
        println!("  Accuracy: {:.1}%", stats.accuracy_percentage);
        println!("  Characters typed: {}", stats.total_characters);
        println!("  Errors: {}", stats.errors);

        let result = clikeyrs::core::TrainingResult::from_statistics(stats);
        println!("\n{} {}", result.emoji(), result.message());
    }
}

/// Run the training session with the given dictionary
fn run_training_session(dictionary: Dictionary, max_time: Option<u32>) {
    let stats = dictionary.stats();
    if !stats.has_sufficient_content() {
        eprintln!("❌ Insufficient content for training.");
        eprintln!(
            "   Found {} blocks with {} characters.",
            stats.total_blocks, stats.total_characters
        );
        eprintln!("   Try a different file or add more content.");
        process::exit(1);
    }

    // Create session configuration
    let session_config = SessionConfig::default();

    let session_config = if let Some(minutes) = max_time {
        session_config.with_duration(std::time::Duration::from_secs(minutes as u64 * 60))
    } else {
        session_config
    };

    // Print session info
    print_session_info(&stats, &session_config);

    // Create and run training session
    let mut session = dictionary.create_session(session_config);
    let mut trainer = match TerminalTrainer::new() {
        Ok(trainer) => trainer,
        Err(e) => {
            eprintln!("❌ Failed to initialize trainer: {}", e);
            process::exit(1);
        }
    };

    println!("\n🚀 Starting training session...");
    println!("Press Ctrl+C to exit at any time.\n");

    match trainer.run_session(&mut session) {
        Ok(summary) => {
            print_session_summary(&summary);
        }
        Err(e) => {
            eprintln!("\n❌ Training session failed: {}", e);
            process::exit(1);
        }
    }
}
