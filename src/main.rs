//! Clikeyrs - A Keyboard Trainer for Programmers
//!
//! Main application entry point that handles command-line arguments,
//! initializes the application, and starts the training session.

use clikeyrs::{
    core::Difficulty, dictionary::SessionConfig, parsers::ParseConfig, ui::Trainer, Config,
    Dictionary, Result, TerminalTrainer,
};
use std::env;
use std::path::Path;
use std::process;

/// Command-line arguments
#[derive(Debug)]
struct Args {
    /// Input file path
    file_path: String,
    /// Difficulty level
    difficulty: Difficulty,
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
        let mut difficulty = Difficulty::Intermediate;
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
                "--difficulty" => {
                    i += 1;
                    if i >= args.len() {
                        return Err(clikeyrs::Error::Config(
                            "Missing difficulty value".to_string(),
                        ));
                    }
                    difficulty = parse_difficulty(&args[i])?;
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
            difficulty,
            debug,
            max_time,
            include_comments,
            include_imports,
        })
    }
}

fn parse_difficulty(s: &str) -> Result<Difficulty> {
    match s.to_lowercase().as_str() {
        "beginner" | "easy" | "b" => Ok(Difficulty::Beginner),
        "intermediate" | "medium" | "i" => Ok(Difficulty::Intermediate),
        "advanced" | "hard" | "a" => Ok(Difficulty::Advanced),
        _ => Err(clikeyrs::Error::Config(format!(
            "Invalid difficulty: {}. Use beginner, intermediate, or advanced",
            s
        ))),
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
    println!("    --difficulty <LEVEL>    Set difficulty level [beginner|intermediate|advanced]");
    println!("                           (default: intermediate)");
    println!("    -t, --time <MINUTES>    Set maximum session time in minutes");
    println!("    --no-comments           Exclude comment blocks from training");
    println!("    --include-imports       Include import/use statements in training");
    println!();
    println!("EXAMPLES:");
    println!("    {} src/main.rs", program_name);
    println!("    {} script.py --difficulty beginner", program_name);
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
    let config = match args.difficulty {
        Difficulty::Beginner => Config::beginner(),
        Difficulty::Intermediate => Config::default(),
        Difficulty::Advanced => Config::advanced(),
    };

    // Validate configuration
    if let Err(e) = config.validate() {
        eprintln!("❌ Configuration error: {}", e);
        process::exit(1);
    }

    // Parse the file
    println!("📖 Parsing file: {}", args.file_path);

    let parse_config = ParseConfig {
        difficulty: args.difficulty,
        include_comments: args.include_comments,
        include_imports: args.include_imports,
        extract_descriptions: !args.debug, // Less verbose in normal mode
        ..ParseConfig::new(args.difficulty)
    };

    let parse_result = match clikeyrs::parsers::parse_file(&args.file_path, parse_config) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("❌ Failed to parse file: {}", e);
            process::exit(1);
        }
    };

    // Create dictionary
    let dictionary = Dictionary::from_parse_result(parse_result, args.file_path.clone());

    if args.debug {
        print_debug_info(&dictionary);
        return;
    }

    // Check if we have enough content
    let stats = dictionary.stats();
    if !stats.has_sufficient_content(args.difficulty) {
        eprintln!("❌ Insufficient content for training.");
        eprintln!(
            "   Found {} blocks with {} characters.",
            stats.total_blocks, stats.total_characters
        );
        eprintln!("   Try a different file or lower difficulty level.");
        process::exit(1);
    }

    // Create session configuration
    let session_config = match args.difficulty {
        Difficulty::Beginner => SessionConfig::beginner(),
        Difficulty::Intermediate => SessionConfig::intermediate(),
        Difficulty::Advanced => SessionConfig::advanced(),
    };

    let session_config = if let Some(minutes) = args.max_time {
        session_config.with_duration(std::time::Duration::from_secs(minutes as u64 * 60))
    } else {
        session_config
    };

    // Print session info
    print_session_info(&stats, &session_config);

    // Create and run training session
    let mut session = dictionary.create_session(session_config);
    let mut trainer = TerminalTrainer::new(config.ui);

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

fn print_debug_info(dictionary: &Dictionary) {
    let stats = dictionary.stats();

    println!("\n🔍 DEBUG MODE - Parse Results");
    println!("═══════════════════════════════════════");
    println!("Language: {}", stats.language.name());
    println!("Total blocks: {}", stats.total_blocks);
    println!("Total characters: {}", stats.total_characters);
    println!("Average block size: {}", stats.average_block_size);

    println!("\nDifficulty distribution:");
    println!("  Easy: {}", stats.difficulty_distribution.easy);
    println!("  Medium: {}", stats.difficulty_distribution.medium);
    println!("  Hard: {}", stats.difficulty_distribution.hard);
    println!("  Expert: {}", stats.difficulty_distribution.expert);

    println!("\nFirst 10 blocks:");
    for (i, block) in dictionary.blocks().iter().take(10).enumerate() {
        println!(
            "  {}. {} ({:?}, {} chars): {}",
            i + 1,
            block.block_type,
            block.difficulty,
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
    println!("Difficulty: {:?}", config.target_difficulty);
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

fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
