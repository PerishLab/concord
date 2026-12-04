use super::input::{
    Input, Recovery, Retained, amended, command, drift, judged, persist, stopped, uncertain,
};
use super::model::{Envelope, Observation, Plan, State};
use super::read::{Detailed, Reader};
use crate::dispatch::acceptance;
use crate::dispatch::forge;
use crate::grammar::close::Observe;
use crate::grammar::settle;
use concord_core::acceptance::{History, Marker, Reference, Target, digest};
use concord_core::{Coordinate, Error, Result};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

pub(super) struct Settle {
    pub command: settle::Settle,
    pub observe: Observe,
    pub coordinate: Coordinate,
    pub input: Input,
    pub execution: forge::Execution,
}

pub(super) struct Prepared {
    pub detailed: Detailed,
    pub target: Target,
    pub declaration: Reference,
    pub body: String,
    pub update: Option<(String, usize)>,
    pub marker: Marker,
    pub reuse: Option<Reference>,
}

struct Judged {
    reference: Reference,
    action: &'static str,
    retained: Retained,
}

impl Settle {
    pub(super) fn reader(&self) -> Reader<'_> {
        Reader {
            observe: &self.observe,
            coordinate: self.coordinate.clone(),
        }
    }

    pub(super) fn acceptance(&self) -> crate::grammar::acceptance::Observe {
        crate::grammar::acceptance::Observe {
            issue: self.command.issue.clone(),
            timeout: self.command.timeout,
            pages: usize::from(self.command.pages),
        }
    }

    pub(super) async fn apply(&self, prepared: Prepared) -> Result<Value> {
        let (current, checked) = self.checklist(&prepared).await?;
        let judged = self.judge(&prepared, &current).await?;
        let (closed, saved) = self.close(&prepared, &judged).await?;
        Ok(json!({
            "schema": "concord.issue-settle/v1",
            "issue": self.coordinate,
            "target": prepared.target,
            "checklist": {
                "updated": checked > 0,
                "checked": checked,
                "review": digest(&prepared.body),
            },
            "acceptance": {
                "action": judged.action,
                "reference": judged.reference,
                "plan": judged.retained.path.map(|path| path.display().to_string()),
            },
            "closure": {
                "schema": "concord.issue-close-result/v1",
                "outcome": "confirmed-closed",
                "attempted": true,
                "current": closed,
                "plan": saved.map(|path| path.display().to_string()),
                "semantics": super::SEMANTICS,
            },
        }))
    }

    async fn checklist(&self, prepared: &Prepared) -> Result<(Detailed, usize)> {
        let show = format!("concord acceptance show {}", self.command.issue);
        let Some((updated, count)) = &prepared.update else {
            let detailed = self.reader().inspect().await?;
            let unchanged = detailed.observation.issue == prepared.detailed.observation.issue
                && detailed.body == prepared.detailed.body;
            if !unchanged {
                return Err(drift(
                    "Issue changed before settlement writes started",
                    &show,
                    None,
                ));
            }
            self.live(prepared, &detailed, &show).await?;
            return Ok((detailed, 0));
        };
        let reader = self.reader();
        let before = reader.head().await?;
        let unchanged = before.issue == prepared.detailed.observation.issue
            && before.body == prepared.detailed.body;
        if !unchanged {
            return Err(drift(
                "Issue body or metadata drifted before checklist update",
                &show,
                None,
            ));
        }
        if let Err(error) = reader.amend(&before.issue, updated).await {
            return Err(amended(error, show));
        }
        let after = self.confirm(prepared, updated, &show).await?;
        self.live(prepared, &after, &show).await?;
        tokio::time::sleep(Duration::from_millis(1100)).await;
        Ok((after, *count))
    }

    async fn confirm(&self, prepared: &Prepared, updated: &str, show: &str) -> Result<Detailed> {
        let wrap = |error| {
            uncertain(
                "concord.settle.indeterminate",
                error,
                Recovery {
                    stage: "checklist-confirmation",
                    command: show.to_owned(),
                    path: None,
                    plan: None,
                },
            )
        };
        let after = self.reader().inspect().await.map_err(wrap)?;
        let history = History::read(&after.snapshot.comments()).map_err(wrap)?;
        let issue = &after.observation.issue;
        let expected = &prepared.detailed.observation.issue;
        let checks = [
            after.body == updated,
            issue.node == expected.node,
            issue.repository == expected.repository,
            issue.state == State::Open,
            issue.writable,
            history.target(&after.snapshot.labels).ok().flatten() == Some(prepared.target),
            history.declaration.as_ref().map(|item| &item.reference) == Some(&prepared.declaration),
        ];
        if !checks.into_iter().all(|ok| ok) {
            return Err(wrap(Error::typed(
                "concord.settle.drift",
                "Issue body, labels or declaration disagreed after checklist update",
            )));
        }
        Ok(after)
    }

    async fn live(&self, prepared: &Prepared, current: &Detailed, show: &str) -> Result<()> {
        super::settle::needs(&current.observation.labels)
            .map_err(|error| stopped(error, show, None))?;
        super::settle::conditions(&current.observation.acceptance, true)
            .map_err(|error| stopped(error, show, None))?;
        if prepared.reuse.is_none() {
            self.release(&current.snapshot, &prepared.marker)
                .await
                .map_err(|error| stopped(error, show, None))?;
        }
        Ok(())
    }

    async fn judge(&self, prepared: &Prepared, current: &Detailed) -> Result<Judged> {
        if let Some(reference) = &prepared.reuse {
            return Ok(Judged {
                reference: reference.clone(),
                action: "reused",
                retained: Retained::default(),
            });
        }
        let envelope = acceptance::compose(
            &current.snapshot,
            &self.input.prose,
            prepared.marker.clone(),
            self.execution.clone(),
        )?;
        envelope.validate(&self.coordinate)?;
        let value = serde_json::to_value(&envelope)
            .map_err(|error| Error::typed("concord.settle.plan", error.to_string()))?;
        let saved = persist(
            self.command.plans.as_deref(),
            "acceptance-plan.json",
            &value,
        )?;
        let show = format!("concord acceptance show {}", self.command.issue);
        let reference = acceptance::publish(&self.acceptance(), &envelope)
            .await
            .map_err(|error| judged(error, show, saved.clone(), value.clone()))?;
        Ok(Judged {
            reference,
            action: "published",
            retained: Retained {
                path: saved,
                plan: Some(value),
            },
        })
    }

    async fn close(
        &self,
        prepared: &Prepared,
        judged: &Judged,
    ) -> Result<(Observation, Option<PathBuf>)> {
        let reader = self.reader();
        let show = format!("concord acceptance show {}", self.command.issue);
        let retained = Some(&judged.retained);
        let ready = reader
            .inspect()
            .await
            .map_err(|error| stopped(error, &show, retained))?;
        let issue = &ready.observation.issue;
        let expected = &prepared.detailed.observation.issue;
        let intact = [
            issue.node == expected.node,
            issue.repository == expected.repository,
            ready.body == prepared.body,
            issue.state == State::Open,
            issue.writable,
        ];
        if !intact.into_iter().all(|ok| ok) {
            return Err(drift(
                "Issue identity, body or state changed before final closure",
                &show,
                retained,
            ));
        }
        let basis = ready
            .observation
            .basis()
            .map_err(|error| stopped(error, &show, retained))?;
        let aligned = [
            basis.declaration == prepared.declaration,
            basis.target == prepared.target,
            basis.closure == judged.reference,
        ];
        if !aligned.into_iter().all(|ok| ok) {
            return Err(drift(
                "acceptance declaration, target or closure drifted before final closure",
                &show,
                retained,
            ));
        }
        let envelope = Envelope {
            version: 1,
            plan: Plan {
                schema: "concord.issue-close-plan/v1".into(),
                issue: self.coordinate.clone(),
                basis,
            },
        };
        let value = serde_json::to_value(&envelope)
            .map_err(|error| Error::typed("concord.settle.plan", error.to_string()))?;
        let saved = persist(self.command.plans.as_deref(), "close-plan.json", &value)?;
        let recover = command(&self.command.issue, saved.as_deref());
        let fail = |stage, error| {
            uncertain(
                "concord.issue.close.indeterminate",
                error,
                Recovery {
                    stage,
                    command: recover.clone(),
                    path: saved.clone(),
                    plan: Some(value.clone()),
                },
            )
        };
        reader
            .close(&envelope.plan.basis.issue)
            .await
            .map_err(|error| fail("request", error))?;
        let after = reader
            .observe()
            .await
            .map_err(|error| fail("confirmation", error))?;
        let confirmed = after.basis().map_err(|error| fail("acceptance", error))?;
        if !confirmed.issue.completed() || !envelope.plan.contains(&confirmed) {
            return Err(fail(
                "confirmation",
                super::fault(
                    "changed",
                    "lifecycle or acceptance basis differs after the close request",
                ),
            ));
        }
        Ok((after, saved))
    }
}
