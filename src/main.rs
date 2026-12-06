//! Command-line interface of slopcheck.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use slopcheck::{Lang, Options, Report, RuleSet, analyze, output};

/// Exit code when a score is above the limit given on the command line.
const EXIT_GATE_FAILED: u8 = 1;
/// Exit code when the analysis could not run.
const EXIT_ERROR: u8 = 2;

#[derive(Parser)]
#[command(version, about = "Measures AI slop in source code without running it")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Analyze source files and report verbosity, erosion and findings
    Check(CheckArgs),
    /// List the slop rules that `check` runs
    Rules {
        /// Only list rules for this language
        #[arg(long, value_parser = parse_language)]
        language: Option<Lang>,
        /// Print the catalog as JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(clap::Args)]
struct CheckArgs {
    /// Files or directories to analyze
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Output format
    #[arg(long, value_enum, default_value_t = Format::Human)]
    format: Format,

    /// Skip the rule catalog; verbosity then counts duplicated blocks only
    #[arg(long)]
    no_rules: bool,

    /// Report `info` rules too and count them toward verbosity
    #[arg(long)]
    include_info: bool,

    /// Analyze files ignored by .gitignore as well
    #[arg(long)]
    no_gitignore: bool,

    /// Glob of paths to leave out, relative to each directory given (repeatable)
    #[arg(long, value_name = "GLOB")]
    exclude: Vec<String>,

    /// Exit with code 1 when verbosity is above this fraction (0 to 1)
    #[arg(long, value_name = "FRACTION", value_parser = parse_fraction)]
    max_verbosity: Option<f64>,

    /// Exit with code 1 when erosion is above this fraction (0 to 1)
    #[arg(long, value_name = "FRACTION", value_parser = parse_fraction)]
    max_erosion: Option<f64>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Human,
    Json,
    Sarif,
}

fn parse_language(value: &str) -> Result<Lang, String> {
    Lang::ALL
        .into_iter()
        .find(|lang| lang.name() == value)
        .ok_or_else(|| {
            let known: Vec<_> = Lang::ALL.iter().map(|lang| lang.name()).collect();
            format!(
                "unknown language `{value}` (expected one of: {})",
                known.join(", ")
            )
        })
}

fn parse_fraction(value: &str) -> Result<f64, String> {
    let fraction: f64 = value
        .parse()
        .map_err(|_| format!("`{value}` is not a number"))?;
    if (0.0..=1.0).contains(&fraction) {
        Ok(fraction)
    } else {
        Err(format!("`{value}` is not between 0 and 1"))
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let outcome = match cli.command {
        Command::Check(args) => check(&args),
        Command::Rules { language, json } => list_rules(language, json),
    };
    match outcome {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn check(args: &CheckArgs) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let options = Options {
        rules: !args.no_rules,
        include_info: args.include_info,
        respect_gitignore: !args.no_gitignore,
        exclude: args.exclude.clone(),
    };
    let report = analyze(&args.paths, &options)?;

    match args.format {
        Format::Human => print!("{}", output::human::render(&report)),
        Format::Json => println!("{}", serde_json::to_string_pretty(&report)?),
        Format::Sarif => {
            let catalog = if options.rules {
                RuleSet::builtin()?.describe()
            } else {
                Vec::new()
            };
            let log = output::sarif::render(&report, &catalog);
            println!("{}", serde_json::to_string_pretty(&log)?);
        }
    }
    for file in &report.skipped_files {
        eprintln!("warning: skipped {}: {}", file.path, file.reason);
    }

    let failures = gate_failures(&report, args);
    for failure in &failures {
        eprintln!("error: {failure}");
    }
    Ok(if failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_GATE_FAILED)
    })
}

/// Describes each score that is above the limit asked for.
fn gate_failures(report: &Report, args: &CheckArgs) -> Vec<String> {
    let gates = [
        ("verbosity", report.scores.verbosity, args.max_verbosity),
        ("erosion", report.scores.erosion, args.max_erosion),
    ];
    gates
        .into_iter()
        .filter_map(|(name, score, limit)| {
            let limit = limit?;
            (score > limit).then(|| format!("{name} {score:.3} is above the limit of {limit:.3}"))
        })
        .collect()
}

fn list_rules(language: Option<Lang>, json: bool) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut catalog = RuleSet::builtin()?.describe();
    if let Some(language) = language {
        catalog.retain(|rule| rule.languages.contains(&language));
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&catalog)?);
        return Ok(ExitCode::SUCCESS);
    }
    for rule in &catalog {
        let languages: Vec<_> = rule.languages.iter().map(|lang| lang.name()).collect();
        let severity = match rule.severity {
            slopcheck::Severity::Warning => "warning",
            slopcheck::Severity::Info => "info",
        };
        println!(
            "{}  [{severity}; {}]\n    {}",
            rule.id,
            languages.join(", "),
            rule.message
        );
    }
    Ok(ExitCode::SUCCESS)
}
