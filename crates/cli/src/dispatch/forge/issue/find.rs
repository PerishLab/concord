use super::super::preflight::{Diagnostic, github as search};
use crate::grammar::issue::{Find, State};
use concord_core::{Error, Result};
use serde::Serialize;
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

const SCHEMA: &str = "concord.issue-find/v1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Node {
    pub node: String,
    pub repository: String,
    pub number: i64,
    pub url: String,
    pub title: String,
    pub state: String,
    pub kind: Option<String>,
    pub updated: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub query: String,
    pub complete: bool,
    pub diagnostics: Vec<Diagnostic>,
    pub nodes: Vec<Node>,
    #[serde(rename = "observed_at")]
    pub observed: u64,
}

pub async fn run(args: &Find) -> Result<Report> {
    let query = query(args)?;
    let found = search::search(search::Request {
        bounds: &args.bounds,
        query: &query,
    })
    .await;
    let mut nodes: Vec<Node> = found.issues.into_iter().map(convert).collect();
    nodes.sort_by(|left, right| {
        left.repository
            .cmp(&right.repository)
            .then_with(|| left.number.cmp(&right.number))
    });
    Ok(Report {
        schema: SCHEMA,
        query,
        complete: found.complete,
        diagnostics: found.diagnostics,
        nodes,
        observed: now(),
    })
}

fn query(args: &Find) -> Result<String> {
    let target = scope(args.owner.as_deref(), args.repository.as_deref())?;
    let state = match args.state {
        State::Open => "is:open",
        State::Closed => "is:closed",
    };
    let mut terms = vec![target, "is:issue".to_string(), state.to_string()];
    let mut labels = BTreeSet::new();
    for raw in &args.label {
        label(raw)?;
        labels.insert(raw.as_str());
    }
    for item in labels {
        terms.push(format!("label:\"{item}\""));
    }
    let built = terms.join(" ");
    if built.len() > 1024 {
        return Err(fault(
            "input",
            "constructed search query exceeds 1024 bytes",
        ));
    }
    Ok(built)
}

fn scope(owner: Option<&str>, repository: Option<&str>) -> Result<String> {
    match (owner, repository) {
        (Some(name), None) => {
            if !account(name) {
                return Err(fault("input", format!("invalid GitHub owner `{name}`")));
            }
            Ok(format!("user:{name}"))
        }
        (None, Some(pair)) => {
            let Some((org, name)) = pair.split_once('/') else {
                return Err(fault(
                    "input",
                    format!("expected OWNER/REPO repository coordinate, got `{pair}`"),
                ));
            };
            if !account(org) || !repo(name) {
                return Err(fault(
                    "input",
                    format!("invalid GitHub repository `{pair}`"),
                ));
            }
            Ok(format!("repo:{org}/{name}"))
        }
        (None, None) => Err(fault(
            "scope",
            "issue find requires either --owner <OWNER> or --repo <OWNER/REPO>",
        )),
        (Some(_), Some(_)) => Err(fault("scope", "--owner and --repo are mutually exclusive")),
    }
}

fn account(value: &str) -> bool {
    let bytes = value.as_bytes();
    let bounded = !bytes.is_empty() && bytes.len() <= 39;
    let edges = bounded && bytes[0] != b'-' && bytes[bytes.len() - 1] != b'-';
    edges
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
}

fn repo(value: &str) -> bool {
    let bounded = !value.is_empty() && value.len() <= 100;
    let named = bounded && value != "." && value != "..";
    named
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

fn label(value: &str) -> Result<()> {
    let trimmed = !value.trim().is_empty() && value == value.trim() && value.len() <= 50;
    let safe =
        !value.contains('"') && !value.contains('\\') && !value.chars().any(char::is_control);
    if trimmed && safe {
        return Ok(());
    }
    Err(fault(
        "input",
        format!("invalid label filter `{value}`; expected trimmed 1..=50 safe characters"),
    ))
}

fn convert(entry: search::Entry) -> Node {
    Node {
        node: entry.id,
        repository: entry.repository.name,
        number: entry.number,
        url: entry.url,
        title: entry.title,
        state: entry.state.to_ascii_lowercase(),
        kind: entry.kind.map(|kind| kind.name),
        updated: entry.updated,
    }
}

fn fault(kind: &str, message: impl Into<String>) -> Error {
    Error::typed(format!("concord.issue.find.{kind}"), message.into())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
