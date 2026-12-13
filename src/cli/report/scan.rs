use super::{verdict_style, RESET};
use crate::cli::models::analysis::AnalysisResult;
use crate::cli::models::metrics::MaintenanceReason;
use crate::cli::models::report::Severity;
use crate::cli::models::scan::ScanResult;
use crate::cli::models::score::Verdict;
use std::fmt::Write;

fn warning_count(item: &AnalysisResult) -> usize {
    item.recommendations
        .iter()
        .filter(|r| matches!(r.severity, Severity::Warning | Severity::Critical))
        .count()
}

pub fn render(result: &ScanResult, lockfile_label: &str, show_all: bool) -> String {
    let mut out = String::new();

    let _ = writeln!(
        out,
        "== SCAN: {} ({} analyzed, {} failed, {} skipped) ==",
        lockfile_label, result.analyzed.len(), result.failed.len(), result.skipped.len()
    );

    let count = |v: Verdict| result.analyzed.iter().filter(|a| a.score.verdict == v).count();
    let _ = writeln!(
        out,
        "{} TRUSTED, {} REVIEW, {} NOT RECOMMENDED",
        count(Verdict::Trusted), count(Verdict::Review), count(Verdict::NotRecommended)
    );

    // Un paquete TRUSTED pero con advertencias (p. ej. una advisory) no se oculta
    let shown: Vec<&AnalysisResult> = result
        .analyzed
        .iter()
        .filter(|a| show_all || a.score.verdict != Verdict::Trusted || warning_count(a) > 0)
        .collect();
    let hidden = result.analyzed.len() - shown.len();

    if shown.is_empty() {
        if !result.analyzed.is_empty() {
            let _ = writeln!(out, "\nNo packages need attention.");
        }
    } else {
        let _ = writeln!(out, "\nSCORE  VERDICT          PACKAGE");
        for item in shown {
            let (label, color) = verdict_style(item.score.verdict);
            let pkg = &item.package;
            let cap = match &item.score.cap_reason {
                Some(reason) => format!(" (capped: {reason})"),
                None => String::new(),
            };
            let warn = match warning_count(item) {
                0 => String::new(),
                1 => " [1 warning]".to_string(),
                n => format!(" [{n} warnings]"),
            };
            let _ = writeln!(
                out,
                "{:>5}  {color}{label:<16}{RESET} {} {}{cap}{warn}",
                item.score.overall, pkg.name, pkg.version
            );
        }
    }

    if hidden > 0 {
        let _ = writeln!(out, "\n{hidden} TRUSTED packages without warnings hidden; use --show-all to list them.");
    }

    if !result.failed.is_empty() {
        let _ = writeln!(out, "\n== FAILED ==");
        for f in &result.failed {
            let _ = writeln!(out, "  {} {}: {}", f.name, f.version, f.error);
        }
    }

    if !result.skipped.is_empty() {
        let _ = writeln!(out, "\n== SKIPPED (not on crates.io) ==");
        for pkg in &result.skipped {
            let _ = writeln!(out, "  {pkg}");
        }
    }

    let rate_limited = result
        .analyzed
        .iter()
        .filter(|a| a.maintenance.reason == Some(MaintenanceReason::RateLimited))
        .count();
    if rate_limited > 0 {
        let _ = writeln!(out, "\nGitHub rate limit reached for {rate_limited} packages; set GITHUB_TOKEN");
    }

    let _ = writeln!(out, "\nInspect details with: trustpkg analyze <crate> --version <version>");

    out.trim_end().to_string()
}