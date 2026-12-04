use clap::Args as Clap;
use std::path::PathBuf;

pub(crate) const HELP: &str = "Post-commit delivery hot path composing optional claim narrowing, Boundary proving, exact Issue/delivery preparation and landing in one invocation. Local preflight verifies the Anchor, clean Member and Integration checkouts, and committed work ahead of base before any mutation. Persists the prepared v2 delivery plan JSON when --plan-out is set or on any pending or failed land so the caller can resume with concord issue delivery land --plan without blind retry.";

#[derive(Clap)]
pub struct Ship {
    pub issue: String,
    #[arg(
        long,
        alias = "narrow-to-diff",
        help = "Shrink the Member Claim to the committed diff from merge-base with the Integration"
    )]
    pub narrow: bool,
    #[arg(long, default_value = "main")]
    pub base: String,
    #[arg(
        long,
        default_value = "plumb",
        help = "Explicit authority: plumb, wharf-native or governance-manual"
    )]
    pub authority: concord_core::delivery::Mode,
    #[arg(
        long,
        value_name = "PATH|-",
        help = "Manual review JSON, required only for governance-manual; see concord cookbook concord.delivery.review"
    )]
    pub review: Option<PathBuf>,
    #[arg(
        long = "no-wait",
        action = clap::ArgAction::SetFalse,
        default_value_t = true,
        help = "Return pending on stdout with exit 3 without waiting for CI; resume with concord issue delivery land --plan"
    )]
    pub wait: bool,
    #[arg(
        long = "plan-out",
        value_name = "PATH",
        help = "Write the prepared v2 delivery plan JSON to PATH for resume with concord issue delivery land"
    )]
    pub plan: Option<PathBuf>,
    #[arg(
        long,
        default_value = "github",
        help = "Delivery adaptor; only github on github.com is supported"
    )]
    pub forge: String,
    #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub timeout: u64,
}
