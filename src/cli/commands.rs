use clap::Parser;
use std::path::Path;
use crate::cli::analysis::engine::run_analysis;
use crate::cli::analysis::scan::run_scan;
use crate::cli::analysis::threshold::{below_threshold, failure_message};
use crate::cli::args::{Cli, Commands, OutputFormat};
use crate::cli::cache::Cache;
use crate::cli::models::analysis::AnalysisResult;
use crate::cli::models::scan::ScanResult;
use crate::cli::report::{json, scan, terminal::render};

const EXIT_BELOW_THRESHOLD: i32 = 1;
const EXIT_ERROR: i32 = 2;

pub async fn run() {
    match execute().await {
        Ok(None) => {}
        Ok(Some(message)) => {
            eprintln!("{message}");
            std::process::exit(EXIT_BELOW_THRESHOLD);
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(EXIT_ERROR);
        }
    }
}

async fn execute() -> Result<Option<String>, Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.commands {
        Commands::Analyze { name, version, format, refresh, fail_under } => {
            let cache = Cache::new(refresh);
            let result = run_analysis(&cache, &name, version.as_deref()).await?;
            handle_output(&result, format)?;
            Ok(fail_under.and_then(|t| {
                let failing = below_threshold(std::slice::from_ref(&result), t);
                failure_message(&failing, t)
            }))
        }
        Commands::Scan { path, all, format, refresh, show_all, fail_under } => {
            let cache = Cache::new(refresh);
            let result = run_scan(&cache, &path, all).await?;
            handle_scan(&result, &path, format, show_all)?;
            Ok(fail_under.and_then(|t| {
                let failing = below_threshold(&result.analyzed, t);
                failure_message(&failing, t)
            }))
        }
    }
}

pub fn handle_output(result: &AnalysisResult, format: OutputFormat) 
-> Result<(), Box<dyn std::error::Error>> {
    match format {
        OutputFormat::Text => {
            let rendered = render(result);
            print!("{}", rendered);
            Ok(())
        }
        OutputFormat::Json => {
            let json_str = json::render(result)?;
            println!("{}", json_str);
            Ok(())
        }
    }
}

pub fn handle_scan(
    result: &ScanResult,
    path: &Path,
    format: OutputFormat,
    show_all: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match format {
        OutputFormat::Text => {
            println!("{}", scan::render(result, &path.display().to_string(), show_all));
            Ok(())
        }
        OutputFormat::Json => {
            println!("{}", json::render(result)?);
            Ok(())
        }
    }
}