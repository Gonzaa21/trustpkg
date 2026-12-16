use crate::cli::models::analysis::AnalysisResult;
use crate::cli::models::report::{EvidenceKind, Recommendation, Severity};
use crate::cli::sources::{crates_io::CratesIo, source::Source};
use crate::cli::score::{popularity::calculate_popularity, maintenance::calculate_maintenance, security::calculate_security, calculator::calculate_score, scorecard::calculate_scorecard};
use crate::cli::models::analysis::Metadata;
use crate::cli::analysis::issues::{detect_issues, detect_scorecard_issues};
use crate::cli::cache::Cache;
use chrono::Utc;

pub async fn run_analysis(
    cache: &Cache,
    name: &str,
    version: Option<&str>,
) -> Result<AnalysisResult, Box<dyn std::error::Error>> {
    let source = CratesIo::new();
    let mut sources = String::from(source.name());
    
    let package = source.fetch(cache, name, version).await?;

    let pop = calculate_popularity(&package);
    let maint = calculate_maintenance(cache, &package).await;
    let scorecard = calculate_scorecard(cache, &package).await;
    if scorecard.is_some() {
        sources.push_str(", openssf-scorecard");
    }

    let mut recommendations = Vec::new();

    let sec = match calculate_security(cache, &package).await {
        Ok(m) => {
            sources.push_str(", osv.dev");
            Some(m)
        }
        Err(e) => {
            recommendations.push(Recommendation {
                severity: Severity::Warning,
                message: "Security could not be verified; score is partial".to_string(),
                evidence: EvidenceKind::Text(e.to_string()),
            });
            None
        }
    };

    recommendations.extend(detect_issues(&package, &maint, sec.as_ref()));
    
    if let Some(sc) = &scorecard {
        recommendations.extend(detect_scorecard_issues(sc));
    }
    
    let score = calculate_score(&package, sec.as_ref(), &maint, &pop);

    let metadata = Metadata {
        analyzed_at: Utc::now(),
        sources,
        trustpkg_version: env!("CARGO_PKG_VERSION").to_string(),
    };


    Ok(AnalysisResult {
        package,
        metadata,
        security: sec,
        maintenance: maint,
        popularity: pop,
        score,
        recommendations,
        scorecard,
    })
}