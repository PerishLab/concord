mod mutate;

use super::issue::observe;
use crate::grammar::issue::Label;
use crate::runtime::github;
use concord_core::{Coordinate, Error, Result};
use runseal::github::{Client, Target, Window};
use serde::Serialize;
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

const SCHEMA: &str = "concord.issue-labels/v1";
const PAGES: usize = 10;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Subject {
    pub node: String,
    #[serde(flatten)]
    pub coordinate: Coordinate,
    pub kind: String,
    pub state: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub issue: Subject,
    pub mutated: bool,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub minted: Vec<String>,
    pub names: Vec<String>,
    #[serde(rename = "observed_at")]
    pub observed: u64,
}

pub(super) struct Handle {
    pub client: Client,
    pub target: Target,
    pub coordinate: Coordinate,
}

pub async fn run(args: &Label) -> Result<Report> {
    let coordinate = Coordinate::parse(&args.issue)?;
    let observed = observe::issue(&coordinate, args.timeout).await?;
    let number = u32::try_from(coordinate.number)
        .map_err(|_| fault("coordinate", "invalid Issue number"))?;
    let target = Target::new(&coordinate.owner, &coordinate.repository, number)
        .map_err(|error| fault("coordinate", error.to_string()))?;
    let client = github::client(args.timeout).map_err(|error| fault("provider", error))?;
    let handle = Handle {
        client,
        target,
        coordinate,
    };
    let names = read(&handle, &observed.node)?;
    if args.add.is_empty() && args.remove.is_empty() {
        return Ok(Report {
            schema: SCHEMA,
            issue: subject(&observed),
            mutated: false,
            added: Vec::new(),
            removed: Vec::new(),
            minted: Vec::new(),
            names,
            observed: now(),
        });
    }
    mutate::apply(&handle, &observed, &names, args)
}

pub(super) fn subject(observed: &observe::Observed) -> Subject {
    Subject {
        node: observed.node.clone(),
        coordinate: observed.coordinate.clone(),
        kind: observed.kind.clone(),
        state: observed.state.clone(),
    }
}

pub(super) fn read(handle: &Handle, node: &str) -> Result<Vec<String>> {
    let mut after: Option<String> = None;
    let mut cursors = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut total: Option<u32> = None;
    for _ in 0..PAGES {
        let window = Window::new(100, after.as_deref()).map_err(provider)?;
        let held = github::observe("issue.labels", || {
            handle.client.labels(&handle.target, &window)
        })
        .map_err(provider)?
        .value;
        if held.target != node || total.is_some_and(|expected| expected != held.total) {
            return Err(fault(
                "changed",
                "GitHub Issue labels changed or belonged to another Issue during observation",
            ));
        }
        total = Some(held.total);
        for row in held.rows {
            if row.name.trim().is_empty() || !names.insert(row.name) {
                return Err(fault(
                    "reply",
                    "GitHub Issue labels contain an empty or repeated name",
                ));
            }
        }
        let Some(next) = held.next else {
            if names.len() != held.total as usize {
                return Err(fault(
                    "reply",
                    "GitHub Issue label count disagrees with reported total",
                ));
            }
            return Ok(names.into_iter().collect());
        };
        if !cursors.insert(next.clone()) {
            return Err(fault("cursor", "GitHub label pagination repeated a cursor"));
        }
        after = Some(next);
    }
    Err(fault(
        "truncated",
        "GitHub Issue labels exceed 10 bounded pages",
    ))
}

pub(super) fn provider(error: runseal::github::Error) -> Error {
    fault("provider", github::describe(error))
}

pub(super) fn fault(kind: &str, message: impl Into<String>) -> Error {
    Error::typed(format!("concord.issue.label.{kind}"), message.into())
}

pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
