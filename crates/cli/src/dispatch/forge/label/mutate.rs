use super::super::issue::observe::Observed;
use super::{Handle, Report, SCHEMA, fault, now, provider, read, subject};
use crate::grammar::issue::Label;
use crate::runtime::github;
use concord_core::Result;
use std::collections::BTreeMap;

const COLOR: &str = "1d76db";

struct Plan {
    add: Vec<String>,
    remove: Vec<String>,
}

enum Target {
    Existing(String, String),
    Mint(String),
}

struct Prepared {
    attach: Vec<Target>,
    detach: Vec<(String, String)>,
}

pub(super) fn apply(
    handle: &Handle,
    observed: &Observed,
    before: &[String],
    args: &Label,
) -> Result<Report> {
    concord_core::automation::admit(&observed.kind)?;
    let plan = validate(&args.add, &args.remove)?;
    let prepared = inspect(handle, &observed.stable, &plan, before)?;
    let mut minted = Vec::new();
    let mut added = Vec::with_capacity(prepared.attach.len());
    for item in prepared.attach {
        let (name, id) = match item {
            Target::Existing(name, id) => (name, id),
            Target::Mint(name) => {
                let created = github::call("issue.mint", || {
                    handle.client.mint(&observed.stable, &name, COLOR)
                })
                .map_err(provider)?
                .value;
                minted.push(name.clone());
                (name, created.id)
            }
        };
        github::call("issue.relabel", || {
            handle.client.relabel(&observed.node, &id, false)
        })
        .map_err(provider)?;
        added.push(name);
    }
    let mut removed = Vec::with_capacity(prepared.detach.len());
    for (name, id) in prepared.detach {
        github::call("issue.relabel", || {
            handle.client.relabel(&observed.node, &id, true)
        })
        .map_err(provider)?;
        removed.push(name);
    }
    let names = read(handle, &observed.node)?;
    verify(&plan, &names)?;
    let mutated = !added.is_empty() || !removed.is_empty() || !minted.is_empty();
    Ok(Report {
        schema: SCHEMA,
        issue: subject(observed),
        mutated,
        added,
        removed,
        minted,
        names,
        observed: now(),
    })
}

fn validate(add: &[String], remove: &[String]) -> Result<Plan> {
    let add = normalize(add)?;
    let remove = normalize(remove)?;
    for key in add.keys() {
        if remove.contains_key(key) {
            return Err(fault(
                "conflict",
                "cannot add and remove the same label in one invocation",
            ));
        }
    }
    Ok(Plan {
        add: add.into_values().collect(),
        remove: remove.into_values().collect(),
    })
}

fn normalize(raw: &[String]) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for item in raw {
        Name(item).check()?;
        out.entry(item.to_ascii_lowercase())
            .or_insert_with(|| item.clone());
    }
    Ok(out)
}

#[derive(Clone, Copy)]
struct Name<'a>(&'a str);

impl Name<'_> {
    fn check(self) -> Result<()> {
        let value = self.0;
        if !self.clean() {
            return Err(fault(
                "invalid",
                format!("invalid label name `{value}`; expected trimmed 1..=50 non-control bytes"),
            ));
        }
        if self.reserved() {
            return Err(fault(
                "reserved",
                format!(
                    "label `{value}` belongs to a reserved governance namespace (acceptance:* or needs:*)"
                ),
            ));
        }
        if self.prefixed() && !self.squad() {
            return Err(fault(
                "invalid",
                format!(
                    "invalid squad coordination label `{value}`; expected `squad:<lowercase-alphanumeric-hyphen>`"
                ),
            ));
        }
        Ok(())
    }

    fn clean(self) -> bool {
        let value = self.0;
        let trimmed = !value.trim().is_empty() && value == value.trim();
        trimmed && value.len() <= 50 && !value.chars().any(char::is_control)
    }

    fn reserved(self) -> bool {
        let lower = self.0.to_ascii_lowercase();
        let acceptance = lower == "acceptance" || lower.starts_with("acceptance:");
        let needs = lower == "needs" || lower.starts_with("needs:");
        acceptance || needs
    }

    fn prefixed(self) -> bool {
        let lower = self.0.to_ascii_lowercase();
        lower == "squad" || lower.starts_with("squad:")
    }

    fn squad(self) -> bool {
        let Some(token) = self.0.strip_prefix("squad:") else {
            return false;
        };
        let bytes = token.as_bytes();
        if bytes.is_empty() || bytes.len() > 44 || token.contains("--") {
            return false;
        }
        let edge = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
        edge(bytes[0])
            && edge(bytes[bytes.len() - 1])
            && bytes.iter().all(|byte| edge(*byte) || *byte == b'-')
    }
}

fn inspect(handle: &Handle, repository: &str, plan: &Plan, before: &[String]) -> Result<Prepared> {
    let mut attach = Vec::new();
    for name in &plan.add {
        if has(before, name) {
            continue;
        }
        match badge(handle, repository, name)? {
            Some((canonical, id)) => attach.push(Target::Existing(canonical, id)),
            None if name.starts_with("squad:") => attach.push(Target::Mint(name.clone())),
            None => {
                return Err(fault(
                    "missing",
                    format!(
                        "label `{name}` does not exist in repository; only valid `squad:<token>` labels are auto-minted"
                    ),
                ));
            }
        }
    }
    let mut detach = Vec::new();
    for name in &plan.remove {
        if !has(before, name) {
            continue;
        }
        let Some((canonical, id)) = badge(handle, repository, name)? else {
            return Err(fault(
                "missing",
                format!("label `{name}` is unreadable in repository"),
            ));
        };
        detach.push((canonical, id));
    }
    Ok(Prepared { attach, detach })
}

fn badge(handle: &Handle, repository: &str, name: &str) -> Result<Option<(String, String)>> {
    let found = github::observe("issue.badge", || {
        handle.client.badge(
            &handle.coordinate.owner,
            &handle.coordinate.repository,
            name,
        )
    })
    .map_err(provider)?
    .value;
    if found.repository != repository {
        return Err(fault("reply", "GitHub label repository identity differs"));
    }
    let Some(item) = found.badge else {
        return Ok(None);
    };
    if !item.name.eq_ignore_ascii_case(name) {
        return Err(fault(
            "reply",
            "GitHub returned a mismatched label identity",
        ));
    }
    Ok(Some((item.name, item.id)))
}

fn has(names: &[String], target: &str) -> bool {
    names.iter().any(|item| item.eq_ignore_ascii_case(target))
}

fn verify(plan: &Plan, names: &[String]) -> Result<()> {
    let present = plan.add.iter().all(|name| has(names, name));
    let absent = plan.remove.iter().all(|name| !has(names, name));
    if present && absent {
        return Ok(());
    }
    Err(fault(
        "disagreement",
        "post-mutation label readback disagreed with requested state; observe the Issue before retrying",
    ))
}
