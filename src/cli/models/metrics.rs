use chrono::{DateTime, Utc};
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct MaintenanceMetrics {
    pub updated_at: Option<DateTime<Utc>>,
    pub repository_archived: Option<bool>,
    pub status: Status,
    pub reason: Option<MaintenanceReason>,
}
#[derive(Debug, Serialize)]
pub struct PopularityMetrics {
    pub downloads: u64,
    pub recent_downloads: u64,
}
#[derive(Debug, Serialize, Clone)]
pub struct SecurityMetrics {
    pub known_advisories: u32,
    pub critical_advisories: u32,
    pub high_advisories: u32,
    pub advisory_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum MaintenanceReason {
    NoRepository,
    NotGithub,
    RepositoryNotFound,
    RateLimited,
    RequestFailed,
}

#[derive(Debug, PartialEq, Serialize)]
pub enum Status {
    Active,
    Inactive,
    Unknown
}
#[derive(Ord, PartialOrd, PartialEq, Eq)]
pub enum VulnSeverity {
    Unknown,
    Low,
    Moderate,
    High,
    Critical,
}

impl From<&str> for VulnSeverity {
    fn from(value: &str) -> Self {
        match value.to_uppercase().as_str() {
            "CRITICAL" =>  Self::Critical,
            "HIGH" => Self::High,
            "MODERATE" => Self::Moderate,
            "LOW" => Self::Low,
            _ => Self::Unknown
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct ScorecardMetrics {
    pub score: f64,
    pub date: String,
    pub checks: Vec<ScorecardCheck>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ScorecardCheck {
    pub name: String,
    pub score: Option<u8>,
    pub reason: String,
}