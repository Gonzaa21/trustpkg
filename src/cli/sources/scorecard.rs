use serde::Deserialize;
use std::time::Duration;
use crate::cli::cache::Cache;

#[derive(Deserialize)]
pub struct ScorecardResponse {
    pub score: f64,
    pub date: String,
    #[serde(default)]
    pub checks: Vec<CheckData>,
}

#[derive(Deserialize)]
pub struct CheckData {
    pub name: String,
    pub score: i32,
    #[serde(default)]
    pub reason: String,
}

pub struct Scorecard {
    client: reqwest::Client,
}

impl Scorecard {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent("trustpkg (https://github.com/Gonzaa21/trustpkg)")
            .build()
            .expect("Failed to build reqwest client");
        Self { client }
    }

    pub async fn fetch(
        &self,
        cache: &Cache,
        owner: &str,
        repo: &str,
    ) -> Result<Option<ScorecardResponse>, Box<dyn std::error::Error>> {
        const SCORECARD_TTL: Duration = Duration::from_secs(24 * 60 * 60);

        let key = format!("scorecard/{owner}/{repo}");
        let cached = cache
            .get(&key, SCORECARD_TTL)
            .and_then(|text| serde_json::from_str::<Option<ScorecardResponse>>(&text).ok());
        if let Some(data) = cached {
            return Ok(data);
        }

        let url = format!("https://api.scorecard.dev/projects/github.com/{owner}/{repo}");
        let response = self.client.get(&url).send().await?;
        let status = response.status();

        if status == reqwest::StatusCode::NOT_FOUND {
            cache.put(&key, "null");
            return Ok(None);
        }
        if !status.is_success() {
            return Err(format!("Scorecard API request failed with status: {status}").into());
        }

        let text = response.text().await?;
        let data: ScorecardResponse = serde_json::from_str(&text)?;
        cache.put(&key, &text);
        Ok(Some(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"date":"2026-11-16","repo":{"name":"github.com/o/r","commit":"abc"},"scorecard":{"version":"v5","commit":"def"},"score":8.9,"checks":[{"name":"Maintained","score":10,"reason":"ok","details":null,"documentation":{"url":"u","short":"s"}},{"name":"Signed-Releases","score":-1,"reason":"no releases found","details":null,"documentation":{"url":"u","short":"s"}}]}"#;

    #[test]
    fn parses_real_response_shape() {
        let resp: ScorecardResponse = serde_json::from_str(SAMPLE).unwrap();
        assert_eq!(resp.score, 8.9);
        assert_eq!(resp.checks.len(), 2);
        assert_eq!(resp.checks[1].score, -1);
    }

    #[test]
    fn cached_null_means_no_data() {
        let parsed: Option<ScorecardResponse> = serde_json::from_str("null").unwrap();
        assert!(parsed.is_none());
    }
}