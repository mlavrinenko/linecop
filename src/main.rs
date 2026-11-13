use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};

use linecop::RunOptions;
use linecop::config::{Count, Limit};
use linecop::report::Format;

/// Files exceed their limits: the codebase needs attention.
const EXIT_VIOLATIONS: u8 = 1;
/// The run could not happen: bad config, missing path, I/O failure. Matches
/// clap's own code for usage errors.
const EXIT_OPERATIONAL: u8 = 2;

#[derive(Parser)]
#[command(
    about = "Patrols your code base to enforce line count limits.",
    version
)]
#[allow(clippy::struct_excessive_bools)]
struct Cli {
    /// Directory to scan (default: the config's `root`, else the current directory).
    path: Option<PathBuf>,

    /// Path to the config file, or `-` for stdin (default: auto-detected).
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// How far up to look for the config: to the repository root, or to the filesystem root.
    #[arg(long, value_enum, default_value = "repo")]
    config_search: linecop::discovery::ConfigSearch,

    /// Skip config discovery and use the built-in 500-line default.
    #[arg(long, conflicts_with = "config")]
    no_config: bool,

    /// Append a line limit: `[LANG=]LINES`; bare caps every file.
    #[arg(long = "limit", value_name = "LANG=LINES")]
    limit: Vec<Limit>,

    /// Append an ignore pattern, matched from the config's root.
    #[arg(long = "ignore", value_name = "PATTERN")]
    ignore: Vec<String>,

    /// Count mode, overriding the config.
    #[arg(long, value_enum)]
    count: Option<Count>,

    /// Suppress output (exit code only).
    #[arg(short, long)]
    quiet: bool,

    /// Output format.
    #[arg(long, default_value = "text", value_enum)]
    format: Format,

    /// Control color output.
    #[arg(long, value_enum, default_value = "auto")]
    color: clap::ColorChoice,

    /// Suppress the warning when no config file is found.
    #[arg(long)]
    no_config_warning: bool,

    /// Scan hidden files and directories (dot-prefixed), overriding the config.
    #[arg(long)]
    hidden: bool,

    /// Report files at or above this percentage of their limit (1-100).
    #[arg(long, default_value = "100", value_parser = clap::value_parser!(u8).range(1..=100))]
    baseline: u8,

    /// Show the N files with the least headroom, worst gauge first.
    #[arg(long, value_name = "N", value_parser = clap::builder::RangedU64ValueParser::<usize>::new().range(1..))]
    top: Option<usize>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Generate a starter .linecop.yaml in the target directory.
    Init {
        /// Custom schema URL to embed in the config file.
        #[arg(long)]
        schema: Option<String>,

        /// Do not embed a yaml-language-server schema comment.
        #[arg(long)]
        no_schema: bool,
    },
    /// Print the JSON Schema for .linecop.yaml configuration.
    Schema,
}

fn run_subcommand(result: Result<String>) -> ExitCode {
    match result {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(EXIT_OPERATIONAL)
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.color {
        clap::ColorChoice::Always => anstream::ColorChoice::Always,
        clap::ColorChoice::Never => anstream::ColorChoice::Never,
        clap::ColorChoice::Auto => anstream::ColorChoice::Auto,
    }
    .write_global();

    match cli.command {
        Some(Command::Init { schema, no_schema }) => {
            let mode = if no_schema {
                linecop::init::SchemaMode::None
            } else if let Some(url) = schema {
                linecop::init::SchemaMode::Custom(url)
            } else {
                linecop::init::SchemaMode::Default
            };
            return run_subcommand(linecop::init::create(
                cli.path.as_deref().unwrap_or_else(|| Path::new(".")),
                &mode,
            ));
        }
        Some(Command::Schema) => return run_subcommand(linecop::schema::generate()),
        None => {}
    }

    if cli.top.is_some() && matches!(cli.format, Format::Paths) {
        eprintln!("error: `--top` cannot be used with `--format paths`");
        return ExitCode::from(EXIT_OPERATIONAL);
    }

    let opts = RunOptions {
        config_path: cli.config.as_deref(),
        config_search: cli.config_search,
        quiet: cli.quiet,
        format: cli.format,
        no_config_warning: cli.no_config_warning,
        limits: &cli.limit,
        ignores: &cli.ignore,
        count: cli.count,
        no_config: cli.no_config,
        baseline: cli.baseline,
        top: cli.top,
        hidden: cli.hidden,
    };

    match linecop::run(cli.path.as_deref(), &opts) {
        Ok(true) => ExitCode::from(EXIT_VIOLATIONS),
        Ok(false) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(EXIT_OPERATIONAL)
        }
    }
}
