use crate::cli::models::analysis::AnalysisResult;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FailedPackage {
    pub name: String,
    pub version: String,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct ScanResult {
    pub analyzed: Vec<AnalysisResult>,
    pub failed: Vec<FailedPackage>,
    pub skipped: Vec<String>,
}