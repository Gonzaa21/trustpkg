use clap::{Parser, Subcommand, ValueEnum};
use std::{fmt::{Display, Formatter, Result}, path::PathBuf};

// CLI struct
#[derive(Parser)]
#[command(name = "trustpkg")]
#[command(about = "Trust Dependency Analyzer", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub commands: Commands,
}

// Commands
#[derive(Subcommand)]
pub enum Commands {
    Analyze {
        name: String,
        #[arg(long, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        #[arg(long)]
        version: Option<String>,
        #[arg(long)]
        refresh: bool,
        #[arg(long, value_parser = clap::value_parser!(u32).range(0..=100))]
        fail_under: Option<u32>,
    },
    Scan {
        #[arg(default_value = "Cargo.lock")]
        path: PathBuf,
        #[arg(long)]
        all: bool,
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        #[arg(long)]
        refresh: bool,
        #[arg(long)]
        show_all: bool,
        #[arg(long, value_parser = clap::value_parser!(u32).range(0..=100))]
        fail_under: Option<u32>,
    }
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Json,
    Text,
}

impl Display for OutputFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Json => write!(f, "json"),
            Self::Text => write!(f, "text"),
        }
    }
}