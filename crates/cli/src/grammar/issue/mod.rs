mod coordination;
mod delivery;

pub use coordination::{Comments, Find, Label, State};
pub use delivery::Delivery;

use clap::Subcommand;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Issue {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Explicit acceptance-bound Issue closure without opening local execution", long_about = super::close::HELP)]
    Close {
        #[command(subcommand)]
        command: super::close::Command,
    },
    #[command(about = "Post-commit delivery hot path: narrow, prove, prepare and land", long_about = super::ship::HELP)]
    Ship(super::ship::Ship),
    #[command(about = "Post-merge/release closure hot path: checklist, judge and close", long_about = super::settle::HELP)]
    Settle(super::settle::Settle),
    #[command(
        about = "Explicit native Issue Phase operations; requires [phase] owner/organization/field and [phase.options] exact native IDs; no stored values or history"
    )]
    Phase {
        #[command(subcommand)]
        command: crate::phase::Command,
    },
    #[command(about = "Bootstrap a fresh Issue-execution estate")]
    Bootstrap,
    #[command(about = "Project one bounded GitHub Issue brief without persisting it")]
    Brief {
        issue: String,
        #[arg(long = "page-size", default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=100))]
        size: u16,
        #[arg(long = "sub-issues-after")]
        children: Option<String>,
        #[arg(long = "blocked-by-after")]
        blockers: Option<String>,
        #[arg(long = "blocking-after")]
        blocking: Option<String>,
        #[arg(long = "pulls-after")]
        pulls: Option<String>,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(about = "Preflight proposed or existing Issue work")]
    Preflight {
        #[command(subcommand)]
        command: Preflight,
    },
    #[command(about = "Derive one bounded graph from native GitHub relationships")]
    Graph {
        issue: String,
        #[arg(long = "page-size", default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=100))]
        size: u16,
        #[arg(long = "max-nodes", default_value_t = 100, value_parser = clap::value_parser!(u16).range(1..=500))]
        nodes: u16,
        #[arg(long = "max-pages", default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=100))]
        pages: u16,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(about = "Evaluate Issue closure readiness from current GitHub facts")]
    Ready(Relations),
    #[command(
        about = "Post a Markdown Issue comment with an execution signature",
        after_help = "The caller may supply CONCORD_AGENT_RUNTIME_VERSION and CONCORD_AGENT_MODEL as public values for the current action. Missing or malformed values are omitted."
    )]
    Comment {
        issue: String,
        #[arg(
            long,
            value_name = "PATH|-",
            default_value = "-",
            conflicts_with = "body",
            help = "Markdown comment body (stdin by default); execution card and marker are appended. Bare JSON documents are refused; fenced JSON in prose is allowed"
        )]
        input: PathBuf,
        #[arg(
            long,
            value_name = "MARKDOWN",
            conflicts_with = "input",
            help = "Inline Markdown comment body (mutually exclusive with --input); bare JSON documents are refused"
        )]
        body: Option<String>,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(
        about = "Read bounded native Issue comments and execution signatures without persisting them"
    )]
    Comments(Comments),
    #[command(
        about = "Observe native Issue labels or apply bounded squad coordination label changes"
    )]
    Label(Label),
    #[command(about = "Search bounded GitHub Issues by owner/repository, state and native labels")]
    Find(Find),
    #[command(about = "Prepare and land exact Issue-led pull requests", long_about = delivery::DELIVERY)]
    Delivery {
        #[command(subcommand)]
        command: Delivery,
    },
    #[command(about = "Attach local execution to one readable typed GitHub Issue")]
    Attach {
        issue: String,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(about = "Read one Issue execution anchor")]
    Show { issue: String },
    #[command(about = "Bind an exact Issue observation for delivery preparation")]
    Prepare {
        issue: String,
        #[arg(long)]
        revision: i64,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(about = "Revalidate an exact Issue delivery preparation")]
    Validate {
        #[arg(long, value_name = "PATH|-", default_value = "-")]
        input: PathBuf,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(
        about = "Record a GitHub Issue transfer and retire an unused source Anchor",
        long_about = "Qualify a direct GitHub redirect from the old Issue coordinate and independently verify the destination Issue and node. The old node comes from its exact local Anchor. Only an unused revision-zero Anchor without a local payload or execution resources can be retired. An existing destination Anchor keeps its identity and resources. Without flags this command previews. --apply confirms a lineage comment on the destination Issue before retiring the old Anchor. If a write outcome is unknown, use --recover for read-only observations. A later explicit apply uses a confirmed existing comment without posting another."
    )]
    Transfer(Transfer),
    #[command(about = "Reconcile a moved Issue when its stable node is unchanged")]
    Reconcile {
        issue: String,
        coordinate: String,
        #[arg(long)]
        revision: i64,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
}

#[derive(clap::Args)]
pub struct Transfer {
    pub issue: String,
    pub destination: String,
    #[arg(long = "source-node")]
    pub old: String,
    #[arg(long = "destination-node")]
    pub node: String,
    #[arg(
        long,
        help = "Record the qualified transfer and settle local execution"
    )]
    pub apply: bool,
    #[arg(
        long,
        conflicts_with = "apply",
        help = "Observe the GitHub record and local settlement without writing"
    )]
    pub recover: bool,
    #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub timeout: u64,
}

#[derive(Subcommand)]
pub enum Preflight {
    #[command(about = "Find probable duplicate work for a proposed Issue")]
    Proposed {
        repository: String,
        #[arg(long)]
        kind: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        outcome: String,
        #[arg(long = "page-size", default_value_t = 50, value_parser = clap::value_parser!(u16).range(1..=100))]
        size: u16,
        #[arg(long = "max-pages", default_value_t = 4, value_parser = clap::value_parser!(u16).range(1..=20))]
        pages: u16,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(
        about = "Explain native relationships and active execution for an existing Issue",
        long_about = "Explain native relationships and active execution for an existing Issue, and report missing or empty required Markdown sections before Member work. Feature: Problem, Outcome, Acceptance, Non-goals. Bug: Problem, Evidence, Expected outcome, Acceptance, Non-goals. Task: Outcome, Scope, Acceptance, Non-goals. Use level-two headings (##), or level-three headings (###) as rendered by GitHub Issue Forms when no ## headings are present outside blockquotes, with nonempty content; quoted, fenced and repeated headings do not establish valid sections. Preflight reports section advice; attach and Member operations keep their own admission checks, and complete describes observation coverage. Auto and unknown types remain read-only."
    )]
    Existing(Relations),
    #[command(
        about = "Read a bounded handoff for OWNER/REPO#NUMBER in this estate",
        long_about = "Show native relations, linked PRs, comment history and local observations for OWNER/REPO#NUMBER. Read linked comments in full for qualifications. On gaps use issue brief, issue comments and preflight existing. Run issue ready for acceptance and refresh before acting. No comment establishes blocking or permission."
    )]
    Handoff(Relations),
}

#[derive(clap::Args)]
pub struct Relations {
    pub issue: String,
    #[command(flatten)]
    pub bounds: Bounds,
}

#[derive(clap::Args)]
pub struct Bounds {
    #[arg(long = "page-size", default_value_t = 50, value_parser = clap::value_parser!(u16).range(1..=100))]
    pub size: u16,
    #[arg(long = "max-pages", default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=100))]
    pub pages: u16,
    #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub timeout: u64,
}

impl Command {
    pub(crate) fn remote(&self) -> bool {
        matches!(
            self,
            Self::Brief { .. }
                | Self::Graph { .. }
                | Self::Ready(_)
                | Self::Comment { .. }
                | Self::Comments(_)
                | Self::Label(_)
                | Self::Find(_)
        )
    }

    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Bootstrap => "issue.bootstrap",
            Self::Close { command } => command.name(),
            Self::Ship(_) => "issue.ship",
            Self::Settle(_) => "issue.settle",
            Self::Phase { command } => command.name(),
            Self::Brief { .. } => "issue.brief",
            Self::Preflight { command } => command.name(),
            Self::Graph { .. } => "issue.graph",
            Self::Ready(_) => "issue.ready",
            Self::Comment { .. } => "issue.comment",
            Self::Comments(_) => "issue.comments",
            Self::Label(_) => "issue.label",
            Self::Find(_) => "issue.find",
            Self::Delivery { command } => command.name(),
            Self::Attach { .. } => "issue.attach",
            Self::Show { .. } => "issue.show",
            Self::Prepare { .. } => "issue.prepare",
            Self::Validate { .. } => "issue.validate",
            Self::Reconcile { .. } => "issue.reconcile",
            Self::Transfer(_) => "issue.transfer",
        }
    }
}

impl Preflight {
    fn name(&self) -> &'static str {
        match self {
            Self::Proposed { .. } => "issue.preflight.proposed",
            Self::Handoff(_) => "issue.preflight.handoff",
            Self::Existing(_) => "issue.preflight.existing",
        }
    }
}
