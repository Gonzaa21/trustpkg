use crate::cli::cache::Cache;
use crate::cli::models::metrics::{ScorecardCheck, ScorecardMetrics};
use crate::cli::models::package::Package;
use crate::cli::sources::github::parse_github_url;
use crate::cli::sources::scorecard::{Scorecard, ScorecardResponse};

impl From<ScorecardResponse> for ScorecardMetrics {
    fn from(resp: ScorecardResponse) -> Self {
        ScorecardMetrics {
            score: resp.score,
            date: resp.date,
            checks: resp
                .checks
                .into_iter()
                .map(|c| ScorecardCheck {
                    name: c.name,
                    score: u8::try_from(c.score).ok(),
                    reason: c.reason,
                })
                .collect(),
        }
    }
}

pub async fn calculate_scorecard(cache: &Cache, package: &Package) -> Option<ScorecardMetrics> {
    let (owner, repo) = parse_github_url(package.repository.as_deref()?)?;
    let resp = Scorecard::new().fetch(cache, &owner, &repo).await.ok().flatten()?;
    Some(ScorecardMetrics::from(resp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::sources::scorecard::CheckData;

    #[test]
    fn minus_one_becomes_no_data() {
        let resp = ScorecardResponse {
            score: 8.9,
            date: "2026-11-16".to_string(),
            checks: vec![
                CheckData { name: "Maintained".to_string(), score: 10, reason: String::new() },
                CheckData { name: "Signed-Releases".to_string(), score: -1, reason: "no releases found".to_string() },
            ],
        };
        let metrics = ScorecardMetrics::from(resp);
        assert_eq!(metrics.checks[0].score, Some(10));
        assert_eq!(metrics.checks[1].score, None);
    }
}