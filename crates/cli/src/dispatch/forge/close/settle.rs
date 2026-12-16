use super::input::{Input, preflight};
use super::model::{Envelope, Plan, State};
use super::steps::{Prepared, Settle};
use crate::dispatch::acceptance;
use crate::dispatch::forge;
use crate::grammar::close::Observe;
use crate::grammar::settle;
use concord_core::acceptance::{
    Evaluation, History, Marker, Reference, Target, Verdict, check, digest, sections, tally,
};
use concord_core::{Coordinate, Error, Result};
use serde_json::{Value, json};

const PREVIEW: &str =
    "preview only; no provider writes occurred; pass --apply to execute explicitly";

pub(in crate::dispatch) async fn run(command: settle::Settle, output: bool) -> Result<()> {
    let coordinate = Coordinate::parse(&command.issue)?;
    preflight(command.plans.as_deref())?;
    let input = Input::read(&command.input)?;
    let execution = forge::execution()?;
    let observe = Observe {
        issue: command.issue.clone(),
        timeout: command.timeout,
        pages: command.pages,
    };
    let settle = Settle {
        command,
        observe,
        coordinate,
        input,
        execution,
    };
    let prepared = settle.prepare().await?;
    let report = if settle.command.apply {
        settle.apply(prepared).await?
    } else {
        settle.preview(&prepared)?
    };
    crate::dispatch::emit(report, output)
}

impl Settle {
    pub(super) async fn release(
        &self,
        snapshot: &acceptance::Snapshot,
        marker: &Marker,
    ) -> Result<()> {
        let Marker::Closure {
            target: Target::Release,
            release: Some(release),
            verification,
            ..
        } = marker
        else {
            return Ok(());
        };
        let fact =
            acceptance::release(&self.acceptance(), &snapshot.header, release, *verification)
                .await?;
        if fact.verdict == Verdict::Satisfied {
            return Ok(());
        }
        Err(Error::detailed(
            "concord.settle.release",
            format!(
                "proposed release evidence is not satisfied ({:?}): {}; resolve release authority or distribution before settling",
                fact.verdict, fact.reason
            ),
            json!({"verdict": fact.verdict, "reason": fact.reason}),
        ))
    }

    async fn prepare(&self) -> Result<Prepared> {
        let detailed = self.reader().inspect().await?;
        let issue = &detailed.observation.issue;
        issue.ordinary()?;
        if issue.state != State::Open || !issue.writable {
            return Err(super::fault(
                "precondition",
                "settle requires an open Issue with current update capability",
            ));
        }
        needs(&detailed.observation.labels)?;
        let history = History::read(&detailed.snapshot.comments())?;
        let target = history.target(&detailed.snapshot.labels)?.ok_or_else(|| {
            Error::typed(
                "concord.settle.declaration",
                "settle requires an adopted acceptance declaration; run concord acceptance declare and apply first",
            )
        })?;
        let declaration = history
            .declaration
            .as_ref()
            .ok_or_else(|| {
                Error::typed(
                    "concord.settle.declaration",
                    "settle requires a current acceptance declaration",
                )
            })?
            .reference
            .clone();
        conditions(&detailed.observation.acceptance, false)?;
        let update = checklist(&detailed.body, self.command.checklist)?;
        let body = update
            .as_ref()
            .map(|(text, _)| text.clone())
            .unwrap_or_else(|| detailed.body.clone());
        let marker = self.input.marker(target, declaration.clone(), &body)?;
        let reuse = reusable(&update, &history, &marker, &detailed.observation.acceptance);
        if reuse.is_some() {
            if detailed.observation.acceptance.verdict != Verdict::Satisfied {
                return Err(super::diagnostic::refused(&detailed.observation.acceptance));
            }
        } else {
            self.release(&detailed.snapshot, &marker).await?;
        }
        Ok(Prepared {
            detailed,
            target,
            declaration,
            body,
            update,
            marker,
            reuse,
        })
    }

    fn preview(&self, prepared: &Prepared) -> Result<Value> {
        let before = digest(&prepared.detailed.body);
        let after = digest(&prepared.body);
        let acceptance = if prepared.update.is_none() && prepared.reuse.is_none() {
            Some(acceptance::compose(
                &prepared.detailed.snapshot,
                &self.input.prose,
                prepared.marker.clone(),
                self.execution.clone(),
            )?)
        } else {
            None
        };
        let close = if prepared.reuse.is_some() {
            let basis = prepared.detailed.observation.basis()?;
            Some(Envelope {
                version: 1,
                plan: Plan {
                    schema: "concord.issue-close-plan/v1".into(),
                    issue: self.coordinate.clone(),
                    basis,
                },
            })
        } else {
            None
        };
        let checklist = match &prepared.update {
            Some((_, count)) => json!({
                "action": "update",
                "unchecked": count,
                "before_review": before,
                "after_review": after,
            }),
            None => json!({
                "action": "skip",
                "unchecked": 0,
                "before_review": before,
                "after_review": after,
            }),
        };
        let judge = json!({
            "action": if prepared.reuse.is_some() { "skip" } else { "publish" },
            "target": prepared.target,
            "declaration": prepared.declaration,
            "review": after,
            "marker": prepared.marker,
            "reused": prepared.reuse,
            "plan": acceptance,
        });
        let finish = json!({
            "action": "close",
            "issue": self.coordinate,
            "basis_review": after,
            "plan": close,
        });
        Ok(json!({
            "schema": "concord.issue-settle-preview/v1",
            "apply": false,
            "issue": self.coordinate,
            "target": prepared.target,
            "steps": {
                "checklist": checklist,
                "acceptance": judge,
                "close": finish,
            },
            "semantics": PREVIEW,
        }))
    }
}

pub(super) fn needs(labels: &[String]) -> Result<()> {
    let blocking: Vec<_> = labels
        .iter()
        .filter(|label| label.starts_with("needs:"))
        .cloned()
        .collect();
    if blocking.is_empty() {
        return Ok(());
    }
    Err(super::fault(
        "needs",
        format!(
            "resolve the operated Issue's needs labels before closing it: {}",
            blocking.join(", ")
        ),
    ))
}

pub(super) fn conditions(evaluation: &Evaluation, settled: bool) -> Result<()> {
    let required: &[&str] = if settled {
        &["sections", "checklist", "children", "blockers"]
    } else {
        &["sections", "children", "blockers"]
    };
    for name in required {
        if !satisfied(evaluation, name) {
            return Err(Error::typed(
                "concord.settle.conditions",
                format!("Issue condition `{name}` is not satisfied; inspect concord issue ready"),
            ));
        }
    }
    Ok(())
}

fn checklist(body: &str, update: bool) -> Result<Option<(String, usize)>> {
    let section = sections(body).remove("acceptance").unwrap_or_default();
    let (total, open) = tally(&section);
    if total == 0 {
        return Err(Error::typed(
            "concord.settle.checklist",
            "Acceptance section has no checklist items",
        ));
    }
    if open == 0 {
        return Ok(None);
    }
    if !update {
        return Err(Error::typed(
            "concord.settle.checklist",
            format!(
                "Acceptance section has {open} unchecked item(s); check them or pass --check-checklist"
            ),
        ));
    }
    let (updated, count) = check(body);
    let after = sections(&updated).remove("acceptance").unwrap_or_default();
    let (_, remaining) = tally(&after);
    if count != open || remaining != 0 {
        return Err(Error::typed(
            "concord.settle.checklist",
            "Acceptance checklist could not be settled cleanly without altering other sections",
        ));
    }
    Ok(Some((updated, count)))
}

fn reusable(
    update: &Option<(String, usize)>,
    history: &History,
    marker: &Marker,
    evaluation: &Evaluation,
) -> Option<Reference> {
    if update.is_some() {
        return None;
    }
    let record = history.closure.as_ref()?;
    let fresh = satisfied(evaluation, "freshness")
        && satisfied(evaluation, "review")
        && satisfied(evaluation, "judgment");
    if fresh && &record.marker == marker {
        Some(record.reference.clone())
    } else {
        None
    }
}

fn satisfied(evaluation: &Evaluation, name: &str) -> bool {
    evaluation
        .checks
        .iter()
        .any(|check| check.name == name && check.fact.verdict == Verdict::Satisfied)
}
