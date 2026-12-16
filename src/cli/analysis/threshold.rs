use crate::cli::models::analysis::AnalysisResult;

const MAX_LISTED: usize = 10;

pub fn below_threshold(results: &[AnalysisResult], threshold: u32) -> Vec<&AnalysisResult> {
    results.iter().filter(|r| r.score.overall < threshold).collect()
}

pub fn failure_message(failing: &[&AnalysisResult], threshold: u32) -> Option<String> {
    if failing.is_empty() {
        return None;
    }

    let mut msg = format!(
        "{} package(s) below the trust score threshold of {threshold}:",
        failing.len()
    );
    for r in failing.iter().take(MAX_LISTED) {
        msg.push_str(&format!(
            "\n  {} {}: {}",
            r.package.name, r.package.version, r.score.overall
        ));
    }
    if failing.len() > MAX_LISTED {
        msg.push_str(&format!("\n  ... and {} more", failing.len() - MAX_LISTED));
    }
    Some(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::models::analysis::Metadata;
    use crate::cli::models::metrics::{MaintenanceMetrics, PopularityMetrics, Status};
    use crate::cli::models::package::Package;
    use crate::cli::models::score::{TrustScore, Verdict};
    use chrono::Utc;

    fn result(name: &str, version: &str, overall: u32) -> AnalysisResult {
        AnalysisResult {
            package: Package {
                name: name.to_string(),
                version: version.to_string(),
                description: None,
                repository: None,
                created_at: Utc::now(),
                downloads: 0,
                recent_downloads: 0,
                updated_at: Utc::now(),
                keywords: vec![],
                license: None,
                yanked: false,
            },
            metadata: Metadata {
                analyzed_at: Utc::now(),
                sources: String::new(),
                trustpkg_version: String::new(),
            },
            security: None,
            maintenance: MaintenanceMetrics {
                updated_at: None,
                repository_archived: None,
                status: Status::Unknown,
                reason: None,
            },
            popularity: PopularityMetrics { downloads: 0, recent_downloads: 0 },
            score: TrustScore {
                overall,
                security: None,
                maintenance: 0,
                popularity: 0,
                is_partial: false,
                cap_reason: None,
                verdict: Verdict::from_score(overall),
            },
            recommendations: vec![],
            scorecard: None,
        }
    }

    #[test]
    fn score_equal_to_threshold_passes() {
        let results = vec![result("a", "1.0.0", 70)];
        assert!(below_threshold(&results, 70).is_empty());
    }

    #[test]
    fn score_one_below_threshold_fails() {
        let results = vec![result("a", "1.0.0", 69)];
        assert_eq!(below_threshold(&results, 70).len(), 1);
    }

    #[test]
    fn no_message_when_everything_passes() {
        let results = vec![result("a", "1.0.0", 90)];
        let failing = below_threshold(&results, 50);
        assert_eq!(failure_message(&failing, 50), None);
    }

    #[test]
    fn message_lists_failures_and_truncates() {
        let results: Vec<AnalysisResult> =
            (0..12).map(|i| result(&format!("pkg{i}"), "1.0.0", 10)).collect();
        let failing = below_threshold(&results, 50);
        let msg = failure_message(&failing, 50).unwrap();

        assert!(msg.contains("12 package(s)"));
        assert!(msg.contains("pkg0 1.0.0: 10"));
        assert!(msg.contains("... and 2 more"));
        assert!(!msg.contains("pkg11"));
    }
}