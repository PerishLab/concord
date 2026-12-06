use clap::{Args, ValueEnum};
use serde::Serialize;

#[derive(Args)]
pub struct Comments {
    pub issue: String,
    #[arg(
        long,
        conflicts_with_all = ["size", "after"],
        value_parser = clap::value_parser!(u16).range(1..=200),
        help = "Return the latest N comments using bounded pagination (up to 20 pages of 100)"
    )]
    pub tail: Option<u16>,
    #[arg(long = "page-size", default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=100))]
    pub size: u16,
    #[arg(long)]
    pub after: Option<String>,
    #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub timeout: u64,
}

#[derive(Args)]
pub struct Label {
    pub issue: String,
    #[arg(
        long = "add",
        value_name = "LABEL",
        help = "Attach label (auto-mints valid squad:<token> labels if absent; refuses acceptance:* and needs:*)"
    )]
    pub add: Vec<String>,
    #[arg(
        long = "remove",
        value_name = "LABEL",
        help = "Detach label (refuses acceptance:* and needs:*)"
    )]
    pub remove: Vec<String>,
    #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub timeout: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Open,
    Closed,
}

#[derive(Args)]
pub struct Find {
    #[arg(
        long,
        conflicts_with = "repository",
        help = "Filter by GitHub owner or organization"
    )]
    pub owner: Option<String>,
    #[arg(
        long = "repo",
        visible_alias = "repository",
        value_name = "OWNER/REPO",
        help = "Filter by exact repository"
    )]
    pub repository: Option<String>,
    #[arg(long, value_enum, default_value_t = State::Open)]
    pub state: State,
    #[arg(
        long = "label",
        value_name = "LABEL",
        help = "Require label (repeatable)"
    )]
    pub label: Vec<String>,
    #[command(flatten)]
    pub bounds: super::Bounds,
}
