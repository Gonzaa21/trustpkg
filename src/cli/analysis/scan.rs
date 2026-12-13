use std::fs;
use crate::cli::cache::Cache;
use std::path::Path;
use crate::cli::models::scan::{ScanResult, FailedPackage};
use crate::cli::lockfile::parse_lockfile;
use crate::cli::analysis::engine::run_analysis;

pub async fn run_scan(
    cache: &Cache,
    path: &Path,
    all: bool,
) -> Result<ScanResult, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path).map_err(|e| {
        format!("Failed to read '{}': {}", path.display(), e)
    })?;

    let parsed = parse_lockfile(&content, all)?;

    if parsed.packages.is_empty() {
        return Err("No eligible packages found in lockfile".into());
    }

    let total = parsed.packages.len();

    let mut analyzed = Vec::new();
    let mut failed = Vec::new();

    for (i, package) in parsed.packages.iter().enumerate() {
        eprintln!(
            "[{}/{}] {} {}",
            i + 1,
            total,
            package.name,
            package.version
        );

        match run_analysis(cache, &package.name, Some(&package.version)).await {
            Ok(result) => analyzed.push(result),
            Err(e) => failed.push(FailedPackage {
                name: package.name.clone(),
                version: package.version.clone(),
                error: e.to_string(),
            }),
        }
    }
    
    if analyzed.is_empty() {
        return Err(format!(
            "None of the {total} packages could be analyzed (first error: {})",
            failed[0].error
        ).into());
    }
    
    analyzed.sort_by_key(|result| result.score.overall);

    Ok(ScanResult {
        analyzed,
        failed,
        skipped: parsed.skipped,
    })
}