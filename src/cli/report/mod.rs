pub mod json;
pub mod terminal;
pub mod scan;

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const CYAN: &str = "\x1b[36m";

use crate::cli::models::score::Verdict;

fn get_score_color(score: u32) -> &'static str {
    if score >= 80 {
        GREEN
    } else if score >= 50 {
        YELLOW
    } else {
        RED
    }
}

fn verdict_style(verdict: Verdict) -> (&'static str, &'static str) {
    match verdict {
        Verdict::Trusted => ("TRUSTED", GREEN),
        Verdict::Review => ("REVIEW", YELLOW),
        Verdict::NotRecommended => ("NOT RECOMMENDED", RED),
    }
}