use concord_core::acceptance::{Step, Target};
use concord_core::{Coordinate, Error, Result};
use serde_json::json;

use super::super::forge;
use super::model::Snapshot;
use super::plan::Envelope;
use crate::grammar::acceptance::{Apply, Observe};

pub(in crate::dispatch) async fn publish(
    args: &Observe,
    plan: &Envelope,
) -> Result<concord_core::acceptance::Reference> {
    plan.validate(&Coordinate::parse(&args.issue)?)?;
    let snapshot = super::observe(args).await?;
    let blocking: Vec<_> = snapshot
        .labels
        .iter()
        .filter(|label| label.starts_with("needs:"))
        .cloned()
        .collect();
    if !blocking.is_empty() {
        return Err(Error::typed(
            "concord.issue.close.needs",
            format!(
                "resolve the operated Issue's needs labels before publishing closure: {}",
                blocking.join(", ")
            ),
        ));
    }
    let recovery = plan.recover(&snapshot)?;
    if recovery.step != Step::Publish {
        return Err(Error::typed(
            "concord.settle.drift",
            "acceptance history changed before closure publication; no write was attempted",
        ));
    }
    let body = plan.plan.intent.body()?;
    let reply = forge::submit(&snapshot.header.node, body, args.timeout)
        .await
        .map_err(|error| {
            if error.code() == "concord.issue.comment.command" {
                error
            } else {
                indeterminate(args, "acceptance", error)
            }
        })?;
    forge::verify(&snapshot.header.coordinate, body, &reply)
        .map_err(|error| indeterminate(args, "acceptance-acknowledgement", error))?;
    let confirmed = super::observe(args)
        .await
        .map_err(|error| indeterminate(args, "acceptance-confirmation", error))?;
    let settled = plan
        .recover(&confirmed)
        .map_err(|error| indeterminate(args, "acceptance-confirmation", error))?;
    if settled.step != Step::Complete {
        return Err(indeterminate(
            args,
            "acceptance-confirmation",
            super::fault(
                "disagreement",
                "published acceptance closure did not settle completely",
            ),
        ));
    }
    settled.reference.ok_or_else(|| {
        indeterminate(
            args,
            "acceptance-confirmation",
            super::fault(
                "disagreement",
                "published acceptance closure reference is absent",
            ),
        )
    })
}

fn indeterminate(args: &Observe, stage: &str, error: Error) -> Error {
    let command = format!("concord acceptance show {}", args.issue);
    Error::detailed(
        "concord.settle.indeterminate",
        format!(
            "acceptance closure write did not confirm ({}); stop without replay and inspect with: {command}",
            error.message()
        ),
        json!({
            "outcome": "unknown",
            "attempted": true,
            "stage": stage,
            "cause_code": error.code(),
            "recovery": command,
        }),
    )
}

pub(super) async fn run(args: Apply, json: bool) -> Result<()> {
    if !args.apply {
        return Err(super::fault(
            "consent",
            "acceptance writes require explicit --apply",
        ));
    }
    let plan: Envelope =
        crate::dispatch::input::read(&args.prepare.input, "prepared acceptance plan")?;
    let args = args.prepare.observe;
    plan.validate(&Coordinate::parse(&args.issue)?)?;
    let execution = forge::execution()?;
    let mut snapshot = super::observe(&args).await?;
    plan.recover(&snapshot)?;
    let writer = Writer {
        args: &args,
        plan: &plan,
    };
    let result = writer.execute(&mut snapshot).await;
    match result {
        Ok(()) => complete(plan, snapshot, execution, json),
        Err(error) if !json => Err(super::fault(
            "partial",
            format!("{error}. Read back the original Issue and recover with the same prepared plan."),
        )),
        Err(error) => Err(super::fault("partial", json!({
            "failure": error.to_string(), "snapshot": snapshot, "plan": plan,
            "semantics": "last confirmed observation only; completion may be unknown; retry the same plan"
        }).to_string())),
    }
}

fn complete(
    plan: Envelope,
    snapshot: Snapshot,
    execution: forge::Execution,
    json: bool,
) -> Result<()> {
    let recovery = plan.recover(&snapshot)?;
    if json {
        let result = json!({
            "recovery": recovery, "snapshot": snapshot,
            "plan": plan, "execution": execution,
            "semantics": "observed complete attestation; no readiness proof, atomic transaction or Issue closing"
        });
        return super::super::emit(json!({"acceptance": result}), true);
    }
    let entry = recovery.reference.and_then(|reference| {
        snapshot
            .entries
            .iter()
            .find(|entry| entry.node == reference.node)
    });
    let written = match entry {
        Some(entry) => {
            crate::output::line(format_args!("GitHub acceptance observed · {}", entry.url))
        }
        None => crate::output::line("GitHub acceptance observed"),
    };
    if written && let Some(signature) = &plan.plan.signature {
        let _ = crate::output::line(signature.text());
    }
    Ok(())
}

struct Writer<'a> {
    args: &'a Observe,
    plan: &'a Envelope,
}

impl Writer<'_> {
    async fn execute(&self, snapshot: &mut Snapshot) -> Result<()> {
        let args = self.args;
        let plan = self.plan;
        if plan.recover(snapshot)?.step == Step::Publish {
            self.publish(snapshot).await?;
        }
        let recovery = plan.recover(snapshot)?;
        if recovery.step == Step::Complete {
            return Ok(());
        }
        let target =
            super::labels::resolve(args, &snapshot.header.repository, recovery.target, true)
                .await?;
        self.refresh(snapshot).await?;
        if plan.recover(snapshot)?.step == Step::Complete {
            return Ok(());
        }
        if let Some(prior) = Target::select(&snapshot.labels)? {
            let label =
                super::labels::resolve(args, &snapshot.header.repository, prior, false).await?;
            self.refresh(snapshot).await?;
            if plan.recover(snapshot)?.step == Step::Complete {
                return Ok(());
            }
            if Target::select(&snapshot.labels)? == Some(prior) {
                let result = super::labels::alter(args, &snapshot.header.node, &label, true).await;
                self.confirm(snapshot, result).await?;
                if Target::select(&snapshot.labels)?.is_some() {
                    return Err(super::fault(
                        "disagreement",
                        "managed predecessor label remains",
                    ));
                }
            }
        }
        if plan.recover(snapshot)?.step != Step::Complete {
            let result = super::labels::alter(args, &snapshot.header.node, &target, false).await;
            self.confirm(snapshot, result).await?;
        }
        if plan.recover(snapshot)?.step != Step::Complete {
            return Err(super::fault(
                "disagreement",
                "managed target update is not observed complete",
            ));
        }
        Ok(())
    }

    async fn publish(&self, snapshot: &mut Snapshot) -> Result<()> {
        let args = self.args;
        let plan = self.plan;
        let body = plan.plan.intent.body()?;
        let result = forge::submit(&snapshot.header.node, body, args.timeout).await;
        let acknowledgment =
            result.and_then(|reply| forge::verify(&snapshot.header.coordinate, body, &reply));
        self.refresh(snapshot).await?;
        if plan.recover(snapshot)?.step == Step::Publish {
            return Err(acknowledgment.err().unwrap_or_else(|| {
                super::fault(
                    "disagreement",
                    "acknowledged comment is absent from complete observation",
                )
            }));
        }
        Ok(())
    }

    async fn refresh(&self, snapshot: &mut Snapshot) -> Result<()> {
        let current = super::observe(self.args).await?;
        *snapshot = current;
        self.plan.recover(snapshot)?;
        Ok(())
    }

    async fn confirm(&self, snapshot: &mut Snapshot, result: Result<()>) -> Result<()> {
        let observed = self.refresh(snapshot).await;
        match (result, observed) {
            (Ok(()), observed) => observed,
            (Err(error), Ok(())) => Err(error),
            (Err(error), Err(observed)) => Err(Error::typed(
                "concord.acceptance.indeterminate",
                format!("mutation: {error}; observation: {observed}"),
            )),
        }
    }
}
