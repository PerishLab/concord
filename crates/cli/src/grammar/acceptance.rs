use clap::{Args as Clap, Subcommand};
use std::path::PathBuf;

pub(crate) const OUTSIDE: &str = "distribution is outside the repository release authority; required exact stable distribution record URL contract <authority>/v1/releases/stable/<marker>/distribution.json";

#[derive(Clap)]
#[command(
    after_help = "Release distribution must match authority.record(...) as the exact stable distribution record URL contract <authority>/v1/releases/stable/<marker>/distribution.json."
)]
pub struct Acceptance {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Read complete current acceptance labels and comment history")]
    Show(Observe),
    #[command(
        about = "Interpret acceptance against live review freshness without writes",
        long_about = "Interpret acceptance against live review freshness without writes. Release distribution must match authority.record(...) as the exact stable distribution record URL contract <authority>/v1/releases/stable/<marker>/distribution.json."
    )]
    Evaluate(Observe),
    #[command(
        about = "Check current PR closing references against an explicit head without writes"
    )]
    Closing(Closing),
    #[command(
        about = "Prepare an Issue-bound declaration plan without provider writes",
        long_about = "Prepare an Issue-bound declaration plan without provider writes. Release declarations include read-only repository authority advice in an explicitly versioned v2 plan. Missing or unknown authority does not change the target or prevent preparation; closure still requires its promised evidence. Source plans remain v1, and apply accepts existing v1 plans."
    )]
    Declare(Prepare),
    #[command(
        about = "Prepare an explicit predecessor amendment without provider writes",
        long_about = "Prepare an explicit predecessor amendment without provider writes. Release amendments include read-only repository authority advice in a v2 plan; advice neither changes the promise nor authorizes closure. Source plans and closure judgments remain v1."
    )]
    Amend(Prepare),
    #[command(
        about = "Prepare a closure attestation without provider writes or Issue closing",
        long_about = "Prepare a closure attestation without provider writes or Issue closing. The caller must review the current Issue conditions and set marker.review to the SHA-256 of the exact Issue body, without trimming or newline normalization. This differs from plan.review, which binds the serialized Issue header. Preparation and apply refuse a closure whose marker.review differs from the current body; Concord never substitutes the reviewer's attestation. For a release target, a satisfied closure requires marker.release with valid JSON of the shape {\"marker\":\"release identifier string\",\"distribution\":\"distribution evidence string\",\"inclusion\":[\"reviewed inclusion evidence string\"]}; distribution must match authority.record(...) as the exact stable distribution record URL contract <authority>/v1/releases/stable/<marker>/distribution.json; an unmet release closure may omit release, and a source closure may omit release or use null. The supplied judgment \"unmet\", verification \"manual\" and remaining entry are example choices, not the reviewer's decision: choose judgment, verification, evidence and remaining, and release when applicable, from the actual review. An unmodified example is refused by the existing reference/digest/review validation before any provider write; evidence and judgment remain the reviewer's findings, and Concord does not judge whether their text is a placeholder."
    )]
    Judge(Prepare),
    #[command(about = "Apply or recover one prepared acceptance plan without closing the Issue")]
    Apply(Apply),
}

#[derive(Clap)]
pub struct Observe {
    pub issue: String,
    #[arg(long = "observe-timeout", default_value_t = 10, value_name = "SECONDS")]
    pub timeout: u64,
    #[arg(long = "max-pages", default_value_t = 20, value_name = "COUNT")]
    pub pages: usize,
}

#[derive(Clap)]
pub struct Prepare {
    #[command(flatten)]
    pub observe: Observe,
    #[arg(long, default_value = "-", value_name = "PATH|-")]
    pub input: PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert!(OUTSIDE.contains("<authority>/v1/releases/stable/<marker>/distribution.json"));
    }
}

impl Command {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Show(_) => "acceptance.show",
            Self::Evaluate(_) => "acceptance.evaluate",
            Self::Closing(_) => "acceptance.closing",
            Self::Declare(_) => "acceptance.declare",
            Self::Amend(_) => "acceptance.amend",
            Self::Judge(_) => "acceptance.judge",
            Self::Apply(_) => "acceptance.apply",
        }
    }
}

#[derive(Clap)]
pub struct Apply {
    #[command(flatten)]
    pub prepare: Prepare,
    #[arg(long)]
    pub apply: bool,
}

#[derive(Clap)]
pub struct Closing {
    #[command(flatten)]
    pub observe: Observe,
    #[arg(long, value_name = "COMMIT")]
    pub head: String,
}
