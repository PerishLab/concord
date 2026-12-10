use clap::Args as Clap;
use std::path::PathBuf;

pub(crate) const HELP: &str = "Post-merge and post-release closure hot path composing optional acceptance checklist update, explicit reviewer closure judgment and completed Issue closure without opening the local estate. Explicit reviewer input JSON (prose, judgment, verification, evidence, optional remaining, and release when target is release) is mandatory. Release distribution must match authority.record(...) as the exact stable distribution record URL contract <authority>/v1/releases/stable/<marker>/distribution.json. Without --apply this command previews exact steps and plans without provider writes. On any unknown write outcome or basis drift it stops immediately without replay and names read-only recovery commands.";

#[derive(Clap)]
pub struct Settle {
    pub issue: String,
    #[arg(
        long,
        value_name = "PATH|-",
        required = true,
        help = "Explicit reviewer closure judgment JSON; never fabricated"
    )]
    pub input: PathBuf,
    #[arg(
        long = "check-checklist",
        help = "Update unchecked items in the Issue Acceptance section before publishing the closure judgment"
    )]
    pub checklist: bool,
    #[arg(
        long = "plan-dir",
        value_name = "DIR",
        help = "Directory where prepared acceptance and closure recovery plans are written"
    )]
    pub plans: Option<PathBuf>,
    #[arg(
        long,
        help = "Execute provider writes; without --apply, preview exact steps and plans without writes"
    )]
    pub apply: bool,
    #[arg(long = "observe-timeout", default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub timeout: u64,
    #[arg(long = "max-pages", default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=20))]
    pub pages: u16,
}

#[cfg(test)]
mod tests {
    #[test]
    fn contract() {
        assert!(super::HELP.contains("<authority>/v1/releases/stable/<marker>/distribution.json"));
        assert!(super::HELP.contains("authority.record"));
    }
}
