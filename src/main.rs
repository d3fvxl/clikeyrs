//! Clikeyrs - A Keyboard Trainer for Programmers
//!
//! Main application entry point that handles command-line arguments,
//! initializes the application, and starts the training session.

use clikeyrs::{
    dictionary::SessionConfig, parsers::{ParseConfig, ParserFactory, AstParser},
    formatters, ui::Trainer, Config, Dictionary, Result, TerminalTrainer,
    core::Language,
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
    /// Maximum session time in minutes
    max_time: Option<u32>,
    /// Include comments
    include_comments: bool,
    /// Include imports
    include_imports: bool,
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
        let mut max_time = None;
        let mut include_comments = true;
        let mut include_imports = false;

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
            max_time,
            include_comments,
            include_imports,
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

    println!("    -t, --time <MINUTES>    Set maximum session time in minutes");
    println!("    --no-comments           Exclude comment blocks from training");
    println!("    --include-imports       Include import/use statements in training");
    println!();
    println!("EXAMPLES:");
    println!("    {} src/main.rs", program_name);
    println!("    {} script.py --time 15", program_name);
    println!("    {} app.js --time 15 --no-comments", program_name);
    println!("    {} main.go --debug", program_name);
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
    let dictionary = Dictionary::from_formatted_blocks(formatted_blocks, language);

    if args.debug {
        print_debug_info(&dictionary);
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
    let session_config = SessionConfig::default();

    let session_config = if let Some(minutes) = args.max_time {
        session_config.with_duration(std::time::Duration::from_secs(minutes as u64 * 60))
    } else {
        session_config
    };

    // Print session info
    print_session_info(&stats, &session_config);

    // Run the training session
    run_training_session(dictionary, args.max_time);
}

fn print_debug_info(dictionary: &Dictionary) {
    let stats = dictionary.stats();

    println!("\n🔍 DEBUG MODE - Parse Results");
    println!("═══════════════════════════════════════");
    println!("Language: {}", stats.language.name());
    println!("Total blocks: {}", stats.total_blocks);
    println!("Total characters: {}", stats.total_characters);
    println!("Average block size: {}", stats.average_block_size);

    println!("\nBlock type distribution:");
    println!("  Functions: {}", stats.block_type_distribution.functions);
    println!("  Types: {}", stats.block_type_distribution.types);
    println!("  Expressions: {}", stats.block_type_distribution.expressions);
    println!("  Other: {}", stats.block_type_distribution.other);

    println!("\nFirst 10 blocks:");
    for (i, block) in dictionary.blocks().iter().take(10).enumerate() {
        println!(
            "  {}. {} ({:?}, {} chars): {}",
            i + 1,
            block.block_type,
            "Mixed",
            block.char_count(),
            truncate_string(&block.text_content(), 60)
        );
    }

    if dictionary.blocks().len() > 10 {
        println!("  ... and {} more blocks", dictionary.blocks().len() - 10);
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

fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
