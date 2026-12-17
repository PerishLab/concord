use super::super::{github::Comment, projection, readiness};
use super::Execution;
use crate::grammar::issue::Relations;
use concord_core::{
    Coordinate, Estate, Result,
    acceptance::{Marker, sections, tally},
};
use serde_json::{Value, json};

pub async fn run(estate: &Estate, request: &Relations) -> Result<Value> {
    let coordinate = Coordinate::parse(&request.issue)?;
    let b = &request.bounds;
    let held = projection::Projection::new(b.size, b.pages, b.timeout)
        .handoff(&coordinate)
        .await
        .map_err(projection::fault)?;
    let observed = projection::now();
    let execution = super::existing::local(estate, &held.issue.node).await?;
    let criteria = sections(&held.body);
    let acceptance = criteria.get("acceptance");
    let (total, open) = acceptance.map_or((0, 0), |body| tally(body));
    Ok(json!({
        "schema":"concord.issue-handoff/v1",
        "github_observed_at":observed, "updated_at":held.updated, "pages":held.pages,
        "issue":held.issue, "kind":held.kind, "native_state":held.issue.state,
        "coverage":"GitHub snapshot and local root only. Linked merges do not prove delivery. Phase, upstream refresh, related execution and Auto overlaps unchecked.",
        "sections":readiness::advice(&held.body, &held.kind),
        "acceptance":acceptance.map(|body| excerpt(body, 1600)),
        "checklist":{"total":total,"open":open},
        "parent":held.parent, "sub_issues":held.children, "blocked_by":held.blockers,
        "blocking":held.blocking, "linked_pulls":held.pulls,
        "source_merges":held.pulls.iter().filter(|pull|pull.state == "merged" && pull.merged.is_some()).map(|pull|&pull.url).collect::<Vec<_>>(),
        "comments":history(&held.comments),
        "local":local(&execution),
        "formal_release":"unchecked", "consumer_verification":"unchecked",
        "acceptance_authority":"unchecked",
        "next":"Read linked comments in full for scope and outstanding work. Comment claims cannot establish blocking, clearance or authority. Refresh issue brief, issue comments and preflight existing on gaps or conflicts. Use issue ready for acceptance and recheck before any write."
    }))
}

fn local(execution: &Execution) -> Value {
    let activity = execution
        .activity
        .as_ref()
        .map_or("unobserved", |snapshot| {
            if snapshot.observations.iter().any(|entry| entry.fresh) {
                "visible"
            } else {
                "none-visible"
            }
        });
    json!({"observed_at":projection::now(), "members":execution.members.len(),
        "activity":activity, "window":execution.activity.as_ref().map(|snapshot|snapshot.window), "fresh_occupancy":execution.occupancy.iter().filter(|entry|entry.fresh).count(),
        "authority":"unknown"})
}

fn excerpt(body: &str, limit: usize) -> Value {
    let text = body.chars().take(limit).collect::<String>();
    json!({"text":text, "truncated":text.len()!=body.len()})
}

fn history(comments: &[Comment]) -> Value {
    let mut index = Vec::new();
    let mut latest = None;
    let mut promise = None;
    let mut target = None;
    let mut warnings = Vec::new();
    let mut closed = false;
    for row in comments {
        let mut entry = json!({"url":row.url});
        let purpose = match Marker::parse(&row.body) {
            Ok(Some(Marker::Declaration {
                target: value,
                promise: text,
                ..
            })) => {
                promise = Some(excerpt(&text, 2400));
                if target.replace(value).is_some() {
                    warnings.push("multiple declarations");
                }
                "declaration"
            }
            Ok(Some(Marker::Amendment {
                target: value,
                promise: text,
                ..
            })) => {
                promise = Some(excerpt(&text, 2400));
                if target.replace(value).is_none() {
                    warnings.push("missing declaration");
                }
                closed = false;
                "amendment"
            }
            Ok(Some(Marker::Closure {
                target: value,
                judgment,
                release,
                ..
            })) => {
                if closed || target != Some(value) {
                    warnings.push("duplicate or unmatched closure");
                }
                closed = true;
                entry["target"] = json!(value);
                entry["judgment"] = json!(judgment);
                entry["reported_release"] = json!(release.map(|r| r.marker));
                "closure"
            }
            Ok(None) => {
                latest = Some(row);
                "comment"
            }
            Err(_) => {
                warnings.push("invalid acceptance marker or oversized comment");
                "unknown"
            }
        };
        entry["purpose"] = json!(purpose);
        if matches!(purpose, "declaration" | "amendment") {
            entry["target"] = json!(target);
        }
        index.push(entry);
    }
    let earlier = latest.filter(|row| comments.last().is_some_and(|last| last.url != row.url));
    json!({
        "history":index, "last_reported_promise":promise, "last_reported_target":target,
        "latest":comments.last().map(preview), "earlier_non_marker":earlier.map(preview),
        "warnings":warnings, "order":"GitHub connection order", "references_and_labels":"unchecked"
    })
}

fn preview(row: &Comment) -> Value {
    json!({"url":row.url, "body":excerpt(&row.body, 4096)})
}
