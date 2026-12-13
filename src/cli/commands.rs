use clap::Parser;
use crate::cli::analysis::scan::run_scan;
use crate::cli::report::scan;
use crate::cli::args::{Cli, Commands};
use crate::cli::analysis::engine::run_analysis;
use crate::cli::models::analysis::AnalysisResult;
use crate::cli::args::OutputFormat;
use crate::cli::report::{terminal::render, json};
use crate::cli::cache::Cache;
use crate::cli::models::scan::ScanResult;
use std::path::Path;

pub async fn run() {
    let cli = Cli::parse();

    let result = match cli.commands {
        Commands::Analyze { name, version, format, refresh } => {
            let cache = Cache::new(refresh);
            match run_analysis(&cache, &name, version.as_deref()).await {
                Ok(analysis_result) => handle_output(&analysis_result, format),
                Err(e) => Err(e),
            }
        },
        Commands::Scan { path, all, format, refresh, show_all } => {
            let cache = Cache::new(refresh);
            match run_scan(&cache, &path, all).await {
                Ok(scan_result) => handle_scan(&scan_result, &path, format, show_all),
                Err(e) => Err(e),
            }
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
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