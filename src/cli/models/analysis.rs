use crate::cli::models::package::Package;
use crate::cli::models::metrics::{SecurityMetrics, MaintenanceMetrics, PopularityMetrics, ScorecardMetrics};
use crate::cli::models::score::TrustScore;
use crate::cli::models::report::Recommendation;
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Metadata { 
    pub analyzed_at: DateTime<Utc>, 
    pub sources: String, 
    pub trustpkg_version: String,
}

#[derive(Debug, Serialize)]
pub struct AnalysisResult {
    pub package: Package,
    pub metadata: Metadata,
    pub security: Option<SecurityMetrics>,
    pub maintenance: MaintenanceMetrics,
    pub popularity: PopularityMetrics,
    pub score: TrustScore,
    pub recommendations: Vec<Recommendation>,
    pub scorecard: Option<ScorecardMetrics>
}