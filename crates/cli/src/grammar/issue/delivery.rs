use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum Delivery {
    #[command(about = "Prepare one exact Issue-led pull-request plan without provider mutation")]
    Prepare {
        issue: String,
        #[arg(
            long,
            default_value = "plumb",
            help = "Explicit authority: plumb, wharf-native or governance-manual"
        )]
        authority: concord_core::delivery::Mode,
        #[arg(
            long,
            value_name = "PATH|-",
            help = "Manual review JSON, required only for governance-manual; see concord cookbook concord.delivery.review"
        )]
        review: Option<PathBuf>,
        #[arg(long)]
        revision: i64,
        #[arg(long, default_value = "main")]
        base: String,
        #[arg(
            long,
            help = "Carry preparation failures through a streamed delivery handoff"
        )]
        handoff: bool,
        #[arg(
            long,
            default_value = "github",
            help = "Delivery adaptor; only github on github.com is supported"
        )]
        forge: String,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
    #[command(about = "Revalidate and merge one exact Issue-led pull-request plan")]
    Land {
        issue: String,
        #[arg(
            long = "no-wait",
            action = clap::ArgAction::SetFalse,
            default_value_t = true,
            help = "Return pending on stdout with exit 3 without waiting for CI; rerun the same plan. Default waits up to 30 minutes; cross-run budgets belong to the caller"
        )]
        wait: bool,
        #[arg(
            long,
            default_value = "plumb",
            help = "Must match the prepared proof authority"
        )]
        authority: concord_core::delivery::Mode,
        #[arg(long, value_name = "PATH|-", default_value = "-")]
        plan: PathBuf,
        #[arg(
            long,
            default_value = "github",
            help = "Delivery adaptor; only github on github.com is supported"
        )]
        forge: String,
        #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
        timeout: u64,
    },
}

impl Delivery {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Prepare { .. } => "issue.delivery.prepare",
            Self::Land { .. } => "issue.delivery.land",
        }
    }
}

pub(super) const DELIVERY: &str = "Prepare and land exact Issue-led pull requests through the qualified native Runseal GitHub adaptor. Only --forge github and github.com origins are supported. No credentials are held by Concord.

New handoffs use envelope v2 with forge kind, host, repository coordinate and repository node. Legacy v1 handoffs retain their GitHub-only meaning and undergo the same current origin, proof, acceptance and provider checks; they cannot opt into another forge. Other or conflicting identities refuse before provider mutation. Existing estate identities are unchanged.

The adaptor exposes bounded Issue/acceptance observations, exact pull facts, checks, mutation and independent readback. Missing platform capabilities refuse rather than appear empty or successful. Codehull, Forgejo and Gitee are unsupported; each requires its own identity namespace and qualification of Issue types/relations, checks, merge and readback. Project capability is separate; URL substitution does not supply a new adaptor. Unknown write outcomes require observation before resuming, never blind replay.";
