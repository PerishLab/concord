pub(crate) mod acceptance;
pub(crate) mod artifact;
pub(crate) mod audit;
pub(crate) mod close;
pub(crate) mod integration;
pub(crate) mod issue;
pub(crate) mod member;
pub(crate) mod project;
pub(crate) mod settle;
pub(crate) mod ship;

use crate::skill::Skill;
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

pub use artifact::Artifact;
pub use audit::Audit;
pub use integration::Integration;
pub use issue::Issue;
pub use member::Member;

#[derive(Parser)]
#[command(version = plumb::version!("CONCORD"), about)]
pub struct Cli {
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,
    #[arg(long, global = true, hide = true)]
    pub space: Option<PathBuf>,
    #[arg(long, global = true)]
    pub home: Option<PathBuf>,
    #[arg(long, global = true)]
    pub releases: Option<String>,
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(
        long = "github-retry",
        global = true,
        value_parser = clap::value_parser!(u8).range(0..=8),
        help = "Extra read-only retries for transient transport errors; GitHub reads default 0, post-plan delivery polling and read-only remote Git (fetch/ls-remote) use 2 when unset, 0 stays fail-fast, writes and git push stay single-shot"
    )]
    pub retry: Option<u8>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Observe acceptance and prepare explicit Issue-bound write plans")]
    Acceptance(acceptance::Acceptance),
    #[command(about = "Observe native GitHub Project planning independently of local execution")]
    Project(project::Project),
    #[command(about = "Inspect Concord configuration")]
    Config(Config),
    #[command(about = "Read code-addressed recovery guidance")]
    Cookbook(Cookbook),
    #[command(about = "Anchor local execution to typed GitHub Issues")]
    Issue(Issue),
    #[command(about = "Manage canonical repository Integrations")]
    Integration(Integration),
    #[command(about = "Manage repository worktree Members")]
    Member(Member),
    #[command(about = "Manage direct private Artifact payload")]
    Artifact(Artifact),
    #[command(about = "Audit Issue estate and external agreement")]
    Audit(Audit),
    #[command(about = "Manage Concord agent skill installations")]
    Skill(Skill),
}

impl Command {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Acceptance(args) => args.command.name(),
            Self::Project(args) => args.command.name(),
            Self::Config(args) => args.command.name(),
            Self::Cookbook(_) => "cookbook",
            Self::Issue(args) => args.command.name(),
            Self::Integration(args) => args.command.name(),
            Self::Member(args) => args.command.name(),
            Self::Artifact(args) => args.command.name(),
            Self::Audit(_) => "audit",
            Self::Skill(args) => crate::skill::name(&args.command),
        }
    }

    pub(crate) fn activity(&self) -> Option<Vec<&str>> {
        match self {
            Self::Acceptance(_) | Self::Project(_) => None,
            Self::Issue(_) => None,
            Self::Integration(_) => None,
            Self::Member(args) => args.command.activity(),
            Self::Artifact(args) => Some(args.command.activity()),
            Self::Audit(_) | Self::Config(_) | Self::Cookbook(_) | Self::Skill(_) => None,
        }
    }
}

#[derive(Args)]
pub struct Cookbook {
    pub code: Option<String>,
}

#[derive(Args)]
pub struct Config {
    #[command(subcommand)]
    pub command: Configure,
}

#[derive(Subcommand)]
pub enum Configure {
    #[command(about = "Print the selected config path")]
    Path,
    #[command(about = "Print resolved runtime configuration")]
    Show,
}

impl Configure {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Path => "config.path",
            Self::Show => "config.show",
        }
    }
}
