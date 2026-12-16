use super::super::delivery::{adaptor, flow, handoff};
use crate::dispatch::{Completion, emit};
use crate::grammar::ship::Ship;
use concord_core::{
    Boundary, Coordinate, Error, Estate, Narrowing, Proving, Relation, Result, delivery,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct Runner<'a> {
    estate: &'a Estate,
    home: &'a Path,
    args: Ship,
    output: bool,
}

struct Prepared {
    narrowed: bool,
    proved: bool,
    claims: Vec<String>,
    plan: delivery::Plan,
    envelope: Value,
    saved: Option<PathBuf>,
}

pub(in crate::dispatch) async fn run(
    estate: &Estate,
    home: &Path,
    args: Ship,
    output: bool,
) -> Result<Completion> {
    let runner = Runner {
        estate,
        home,
        args,
        output,
    };
    runner.execute().await
}

impl Runner<'_> {
    async fn execute(&self) -> Result<Completion> {
        adaptor::select(&self.args.forge)?;
        if (self.args.authority == delivery::Mode::Manual) != self.args.review.is_some() {
            return Err(Error::typed(
                "concord.delivery.review",
                "governance-manual requires --review; other authorities refuse review input",
            ));
        }
        let coordinate = Coordinate::parse(&self.args.issue)?;
        let prepared = self.prepare(&coordinate).await?;
        let outcome = flow::execute(
            self.estate,
            prepared.plan.clone(),
            self.args.wait,
            self.args.timeout,
        )
        .await;
        match outcome {
            Ok(flow::Outcome::Done(report)) => self.done(&prepared, report),
            Ok(flow::Outcome::Pending(pull)) => self.pending(&prepared, pull),
            Err(error) => Err(self.failed(&prepared, error)),
        }
    }

    async fn prepare(&self, coordinate: &Coordinate) -> Result<Prepared> {
        let anchor = self.estate.issue(coordinate).await?;
        let status = self.estate.status(coordinate).await?;
        self.estate.outside(Path::new(&status.worktree.path))?;
        if !status.worktree.clean {
            return Err(Error::typed(
                "concord.member.dirty",
                "Member worktree is not clean; commit or clean changes before shipping",
            ));
        }
        if !status.checkout.clean {
            return Err(Error::typed(
                "concord.member.source",
                "integration checkout is not clean",
            ));
        }
        if status.integration != Relation::Unlanded {
            return Err(Error::typed(
                "concord.ship.empty",
                "Member branch has no unlanded committed work ahead of base",
            ));
        }
        let mut revision = anchor.revision;
        let mut claims = status.member.claims;
        let mut boundary = status.boundary;
        let mut narrowed = false;
        if self.args.narrow {
            let diff = self.estate.delta(coordinate).await?;
            if diff.is_empty() {
                return Err(Error::typed(
                    "concord.ship.empty",
                    "Member branch has no committed file changes ahead of base",
                ));
            }
            if diff != claims {
                let change = self
                    .estate
                    .narrow(&Narrowing {
                        issue: coordinate.clone(),
                        claims: diff,
                        revision,
                    })
                    .await?;
                claims = change.member.claims;
                revision = self.estate.issue(coordinate).await?.revision;
                boundary = Boundary::Absent;
                narrowed = true;
            }
        }
        let mut proved = false;
        if boundary != Boundary::Current {
            self.estate
                .prove(&Proving {
                    issue: coordinate.clone(),
                    revision,
                })
                .await?;
            revision = self.estate.issue(coordinate).await?.revision;
            proved = true;
        }
        let plan = handoff::request(
            self.estate,
            &handoff::Parameters {
                authority: self.args.authority,
                review: self.args.review.as_deref(),
                issue: &self.args.issue,
                revision,
                base: self.args.base.clone(),
                carry: false,
                timeout: self.args.timeout,
            },
        )
        .await?;
        let envelope = handoff::envelope(&plan);
        let saved = match &self.args.plan {
            Some(path) => {
                persist(path, &envelope)?;
                Some(path.clone())
            }
            None => None,
        };
        Ok(Prepared {
            narrowed,
            proved,
            claims,
            plan,
            envelope,
            saved,
        })
    }

    fn done(&self, prepared: &Prepared, delivery: Value) -> Result<Completion> {
        emit(
            json!({
                "schema": "concord.issue-ship/v1",
                "issue": prepared.plan.issue,
                "narrowed": prepared.narrowed,
                "claims": prepared.claims,
                "proved": prepared.proved,
                "plan": prepared.saved.as_ref().map(|path| path.display().to_string()),
                "delivery": delivery,
                "merged": true,
            }),
            self.output,
        )?;
        Ok(Completion::Done)
    }

    fn pending(&self, prepared: &Prepared, pull: i64) -> Result<Completion> {
        let path = self.retain(prepared)?;
        let resume = command(&prepared.plan, self.args.authority, &path);
        emit(
            json!({
                "schema": "concord.issue-ship-pending/v1",
                "status": "pending",
                "issue": prepared.plan.issue,
                "narrowed": prepared.narrowed,
                "proved": prepared.proved,
                "candidate": prepared.plan.delivery.candidate,
                "pull": adaptor::reference(&prepared.plan.delivery.repository, pull)?,
                "plan": path.display().to_string(),
                "resume": resume,
                "cookbook": "concord.delivery.pending",
            }),
            self.output,
        )?;
        Ok(Completion::Pending)
    }

    fn failed(&self, prepared: &Prepared, error: Error) -> Error {
        use delivery::diagnostics::{INSPECT, PREPARE, READBACK};
        let cause = error.details();
        let reported = cause.and_then(|details| details["next"].as_str());
        let next = if reported == Some(PREPARE) {
            PREPARE
        } else {
            READBACK
        };
        let guidance = if reported == Some(next) {
            String::new()
        } else {
            format!(" To diagnose, {INSPECT}. Then {next}.")
        };
        let (retained, retention) = match self.retain(prepared) {
            Ok(path) => {
                let path = path.display().to_string();
                let message = format!("Retained plan at {path}");
                (Some(path), message)
            }
            Err(_) => (None, "The plan could not be retained".to_string()),
        };
        Error::detailed(
            error.code(),
            format!(
                "{}. {}.{guidance}",
                error.message().trim_end_matches('.'),
                retention
            ),
            json!({
                "plan": retained,
                "recovery": {"state": if next == PREPARE { "changed" } else { "inspect" }, "inspect": INSPECT, "next": next},
                "narrowed": prepared.narrowed,
                "proved": prepared.proved,
                "cause": cause,
            }),
        )
    }

    fn retain(&self, prepared: &Prepared) -> Result<PathBuf> {
        if let Some(path) = &prepared.saved {
            return Ok(path.clone());
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = self.home.join("plans").join(format!(
            "ship-{}-{}-{stamp}.json",
            prepared.plan.node,
            std::process::id()
        ));
        persist(&path, &prepared.envelope)?;
        Ok(path)
    }
}

fn persist(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| Error::typed("concord.ship.plan", error.to_string()))?;
    std::fs::write(path, bytes)?;
    Ok(())
}

fn command(plan: &delivery::Plan, authority: delivery::Mode, path: &Path) -> String {
    let kind = match authority {
        delivery::Mode::Plumb => "plumb",
        delivery::Mode::Wharf => "wharf-native",
        delivery::Mode::Manual => "governance-manual",
    };
    format!(
        "concord issue delivery land {} --authority {kind} --plan {}",
        plan.issue.identity(),
        path.display()
    )
}
