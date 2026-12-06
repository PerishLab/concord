use super::signature::{self, Origin};
use crate::grammar::issue::Comments;
use crate::runtime::github;
use concord_core::{Coordinate, Error, Result};
use runseal::github::{Client, Comment, Page, Target, Window};
use serde::Serialize;
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

const SCHEMA: &str = "concord.issue-comments/v1";
const PAGES: usize = 20;
const BYTES: usize = 8 * 1024 * 1024;
const LIMIT: usize = 65_536;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Page,
    Tail,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Subject {
    pub node: String,
    #[serde(flatten)]
    pub coordinate: Coordinate,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Entry {
    pub node: String,
    pub url: String,
    pub created: String,
    pub updated: String,
    pub body: String,
    pub signature: Option<Origin>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub issue: Subject,
    pub mode: Mode,
    pub total: u32,
    #[serde(rename = "requested_after")]
    pub requested: Option<String>,
    #[serde(rename = "has_next_page")]
    pub more: bool,
    #[serde(rename = "end_cursor")]
    pub cursor: Option<String>,
    pub nodes: Vec<Entry>,
    #[serde(rename = "observed_at")]
    pub observed: u64,
}

struct Handle {
    client: Client,
    target: Target,
    coordinate: Coordinate,
}

pub async fn run(args: &Comments) -> Result<Report> {
    let coordinate = Coordinate::parse(&args.issue)?;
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
    match args.tail {
        Some(count) => tail(&handle, count),
        None => page(&handle, args.size, args.after.as_deref()),
    }
}

fn page(handle: &Handle, size: u16, after: Option<&str>) -> Result<Report> {
    let limit = u8::try_from(size).map_err(|_| fault("bounds", "invalid comment page size"))?;
    let held = fetch(handle, limit, after)?;
    let mut seen = BTreeSet::new();
    let mut bytes = 0usize;
    let nodes = convert(&handle.coordinate, held.rows, &mut seen, &mut bytes)?;
    Ok(Report {
        schema: SCHEMA,
        issue: Subject {
            node: held.target,
            coordinate: handle.coordinate.clone(),
        },
        mode: Mode::Page,
        total: held.total,
        requested: after.map(str::to_string),
        more: held.next.is_some(),
        cursor: held.next,
        nodes,
        observed: now(),
    })
}

fn tail(handle: &Handle, count: u16) -> Result<Report> {
    let mut after: Option<String> = None;
    let mut cursors = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut subject: Option<String> = None;
    let mut total: Option<u32> = None;
    let mut bytes = 0usize;
    let mut items = Vec::new();
    for _ in 0..PAGES {
        let held = fetch(handle, 100, after.as_deref())?;
        if subject.as_deref().is_some_and(|node| node != held.target)
            || total.is_some_and(|expected| expected != held.total)
        {
            return Err(fault(
                "changed",
                "GitHub comment history changed during bounded tail observation",
            ));
        }
        subject = Some(held.target);
        total = Some(held.total);
        items.extend(convert(
            &handle.coordinate,
            held.rows,
            &mut seen,
            &mut bytes,
        )?);
        let Some(next) = held.next else {
            if items.len() != held.total as usize {
                return Err(fault(
                    "reply",
                    "GitHub comment count disagrees with reported total",
                ));
            }
            let start = items.len().saturating_sub(usize::from(count));
            items.drain(..start);
            return Ok(Report {
                schema: SCHEMA,
                issue: Subject {
                    node: subject.unwrap_or_default(),
                    coordinate: handle.coordinate.clone(),
                },
                mode: Mode::Tail,
                total: held.total,
                requested: None,
                more: false,
                cursor: None,
                nodes: items,
                observed: now(),
            });
        };
        if !cursors.insert(next.clone()) {
            return Err(fault(
                "cursor",
                "GitHub comment pagination repeated a cursor",
            ));
        }
        after = Some(next);
    }
    Err(fault(
        "truncated",
        "Issue comment history exceeds 20 bounded pages for --tail; paginate explicitly with --page-size and --after",
    ))
}

fn fetch(handle: &Handle, size: u8, after: Option<&str>) -> Result<Page<Comment>> {
    let window = Window::new(size, after).map_err(provider)?;
    let held = github::observe("issue.comments", || {
        handle.client.comments(&handle.target, &window)
    })
    .map_err(provider)?
    .value;
    if held.target.trim().is_empty() {
        return Err(fault(
            "identity",
            "GitHub Issue has no stable node identity",
        ));
    }
    Ok(held)
}

fn convert(
    coordinate: &Coordinate,
    rows: Vec<Comment>,
    seen: &mut BTreeSet<String>,
    bytes: &mut usize,
) -> Result<Vec<Entry>> {
    let prefix = format!(
        "https://github.com/{}/{}/issues/{}#issuecomment-",
        coordinate.owner, coordinate.repository, coordinate.number
    );
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        if !authentic(&row, &prefix) || !seen.insert(row.id.clone()) {
            return Err(fault(
                "identity",
                "GitHub comment has a missing, repeated or foreign identity",
            ));
        }
        *bytes += row.id.len() + row.url.len() + row.body.len();
        if row.body.len() > LIMIT || *bytes > BYTES {
            return Err(fault(
                "bounds",
                "Issue comments exceed the retained byte bound",
            ));
        }
        let signature = signature::parse(&row.body);
        entries.push(Entry {
            node: row.id,
            url: row.url,
            created: row.created,
            updated: row.updated,
            body: row.body,
            signature,
        });
    }
    Ok(entries)
}

fn authentic(row: &Comment, prefix: &str) -> bool {
    let suffix = row.url.strip_prefix(prefix).unwrap_or_default();
    let numeric = !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit());
    let stamped = !row.created.trim().is_empty() && !row.updated.trim().is_empty();
    !row.id.trim().is_empty() && numeric && stamped
}

fn provider(error: runseal::github::Error) -> Error {
    fault("provider", github::describe(error))
}

fn fault(kind: &str, message: impl Into<String>) -> Error {
    Error::typed(format!("concord.issue.comments.{kind}"), message.into())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
