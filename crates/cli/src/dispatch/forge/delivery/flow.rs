#[path = "observed.rs"]
mod observed;

use self::observed::unavailable;
use super::adaptor;
pub(in crate::dispatch::forge) use super::execution::Outcome;
use super::{SHAPE, branches, handoff::Refusal, pull, settle, version};
use crate::dispatch::{Completion, emit, input};
use crate::grammar::issue::Delivery;
use concord_core::authority::Plumb;
use concord_core::delivery::{Check, Preparation, Resume, recall, resume};
use concord_core::{Coordinate, Declaration, Error, Estate, Result, delivery};
use plumb::delivery::Snapshot;
use serde::Deserialize;
use serde_json::json;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u64,
    #[serde(default)]
    forge: Option<adaptor::Identity>,
    #[serde(default)]
    plan: Option<delivery::Plan>,
    #[serde(default)]
    error: Option<Refusal>,
}

struct Flow<'a> {
    estate: &'a Estate,
    plan: delivery::Plan,
    timeout: u64,
}

pub async fn land(estate: &Estate, command: Delivery, output: bool) -> Result<Completion> {
    let Delivery::Land {
        issue,
        wait: blocking,
        authority,
        plan: path,
        timeout,
        forge: _,
    } = command
    else {
        return Err(Error::typed(
            "concord.delivery.command",
            "delivery land received a non-land command",
        ));
    };
    let envelope: Envelope = input::stream(&path, SHAPE)?.ok_or_else(|| {
        Error::typed(
            "concord.delivery.handoff",
            "streamed delivery handoff ended without a plan or preparation refusal",
        )
    })?;
    version(envelope.version)?;
    let plan = match (envelope.plan, envelope.error) {
        (Some(plan), None) => plan,
        (None, Some(error)) => return Err(error.restore()),
        _ => {
            return Err(Error::typed(
                "concord.delivery.envelope",
                "delivery envelope must carry exactly one plan or preparation refusal",
            ));
        }
    };
    adaptor::Identity::validate(envelope.version, envelope.forge.as_ref(), &plan)?;
    if plan.issue != Coordinate::parse(&issue)? {
        return Err(Error::typed(
            "concord.delivery.coordinate",
            "delivery plan Issue or Member does not match the command",
        ));
    }
    if plan.authority.mode() != authority {
        return Err(Error::typed(
            "concord.delivery.authority",
            "land authority does not match the explicitly prepared plan",
        ));
    }
    match execute(estate, plan.clone(), blocking, timeout).await? {
        Outcome::Done(report) => emit(report, output).map(|()| Completion::Done),
        Outcome::Pending(pull) => super::progress::pending(&plan, pull, output),
    }
}

pub(in crate::dispatch::forge) async fn execute(
    estate: &Estate,
    plan: delivery::Plan,
    blocking: bool,
    timeout: u64,
) -> Result<Outcome> {
    let permit = delivery::execution::acquire(estate, &plan).await?;
    let flow = Flow {
        estate,
        plan,
        timeout,
    };
    super::execution::run(permit, async {
        let _watch = crate::runtime::github::watch();
        let mut wait = settle::Wait::new();
        loop {
            match flow.apply().await? {
                Outcome::Done(report) => return Ok(Outcome::Done(report)),
                Outcome::Pending(pull) if !blocking => return Ok(Outcome::Pending(pull)),
                Outcome::Pending(pull) => settle::wait(&mut flow.client(), pull, &mut wait).await?,
            }
        }
    })
    .await
}

impl Flow<'_> {
    async fn apply(&self) -> Result<Outcome> {
        let integration = self.plan.member.integration.guard(self.estate)?;
        let observed = self.observe().await?;
        let mut resumed = self
            .reenter(&observed.snapshot)
            .await
            .map_err(|error| self.narrative(error, &observed))?;
        if !resumed.released {
            branches::clean(self.estate, &self.plan.member.integration, self.timeout).await?;
        }
        let preparation = self.plan.delivery.preparation();
        let mut provider = self.provider(&preparation, resumed.released).await?;
        let mut held = provider.locate(resumed.reference.as_ref()).await?;
        if let Some(number) = held
            .as_ref()
            .filter(|pull| !provider.current(pull))
            .map(|pull| pull.number)
        {
            super::progress::active(&resumed)?;
            self.mutation(Check::Confirm).await?;
            provider.publish().await?;
            self.mutation(Check::Confirm).await?;
            held = Some(provider.refresh(number).await?);
        }
        if held.is_none() {
            super::progress::active(&resumed)?;
            self.mutation(Check::Confirm).await?;
            provider.publish().await?;
            self.mutation(Check::Confirm).await?;
            held = Some(provider.raise().await?);
        }
        let mut held = held.expect("missing pull was created");
        if held.state == pull::State::Closed {
            settle::merged(&held)?;
        }
        if !resumed.released {
            resumed.revision = self.attach(&held, resumed.revision).await?;
        }
        if held.state == pull::State::Open {
            super::progress::active(&resumed)?;
            if provider.pending(held.number).await? {
                self.mutation(Check::Confirm).await?;
                return Ok(Outcome::Pending(held.number));
            }
            self.mutation(Check::Execute).await?;
            provider.mark(self.plan.authority.mode()).await?;
            let ready = self.mutation(Check::Confirm).await?;
            let squash = settle::squash(&ready.preparation)?;
            let attempted = provider.settle(held.number, &squash).await;
            held = provider.view(held.number).await?;
            match attempted {
                _ if held.state == pull::State::Merged => {}
                Ok(pull::Merge::Pending) => return Ok(Outcome::Pending(held.number)),
                Ok(pull::Merge::Merged) => {}
                Err(error) => return Err(error),
            }
        }
        let merge = settle::merged(&held)?;
        let reference = pull::reference(&self.plan.delivery.repository, held.number)?;
        let completion = self
            .estate
            .complete(
                &integration,
                &delivery::Settlement {
                    space: self.plan.space.clone(),
                    authority: self.plan.authority.clone(),
                    issue: self.plan.issue.clone(),
                    prepared: self.plan.revision,
                    revision: resumed.revision,
                    member: self.plan.member.clone(),
                    boundary: self.plan.boundary.clone(),
                    reference,
                    base: self.plan.delivery.base.clone(),
                    candidate: self.plan.delivery.candidate.clone(),
                    merge: merge.clone(),
                    pushed: vec![
                        plumb::delivery::Pushed {
                            branch: self.plan.delivery.projection.clone(),
                            head: self.plan.delivery.candidate.clone(),
                        },
                        plumb::delivery::Pushed {
                            branch: self.plan.delivery.branch.clone(),
                            head: self.plan.delivery.source.clone(),
                        },
                    ],
                },
            )
            .await
            .map_err(|error| {
                if error.code() != "concord.member.cleanup" {
                    return error;
                }
                Error::detailed(
                    error.code(),
                    format!(
                        "Pull request #{} was confirmed merged at {merge}. {error} Resume with concord issue delivery land {} --plan <prepared-file> using the same plan and proof authority.",
                        held.number,
                        self.plan.issue.identity()
                    ),
                    error.details().cloned().unwrap_or_default(),
                )
            })?;
        let report = provider.report(held);
        Ok(Outcome::Done(json!({
            "schema": "concord.issue-delivery-land/v3",
            "issue": self.plan.issue,
            "revision": completion.revision,
            "pull": report.pull,
            "candidate": report.candidate,
            "merge": merge,
            "integration": {"head": completion.head},
            "released": completion.released,
            "retired": completion.retired,
            "merged": true,
        })))
    }

    async fn reenter(&self, snapshot: &Snapshot) -> Result<Resume> {
        let refusal = match resume::<Plumb>(self.estate, &self.plan, snapshot).await {
            Err(error) if error.code() == "concord.delivery.authority" => error,
            resumed => return resumed,
        };
        let Ok(resumed) = recall(self.estate, &self.plan, snapshot).await else {
            return Err(refusal);
        };
        let preparation = self.plan.delivery.preparation();
        let Ok(mut provider) = self.provider(&preparation, resumed.released).await else {
            return Err(refusal);
        };
        match provider.locate(resumed.reference.as_ref()).await {
            Ok(Some(pull)) if pull.state == pull::State::Merged => Ok(resumed),
            _ => Err(refusal),
        }
    }

    async fn provider<'p>(
        &'p self,
        preparation: &'p Preparation,
        released: bool,
    ) -> Result<pull::Service<'p>> {
        let identity = match released {
            true => Path::new(&self.plan.member.integration.path),
            false => preparation.root.as_path(),
        };
        pull::Service::open(preparation, identity, self.client()).await
    }

    fn client(&self) -> adaptor::Client<'_> {
        adaptor::Client {
            repository: &self.plan.delivery.repository,
            timeout: self.timeout,
        }
    }

    async fn mutation(&self, check: Check) -> Result<delivery::Validation> {
        pull::fetch(&self.plan.delivery.root)
            .await
            .map_err(|error| unavailable(&error, "Git fetch", &["base.commit", "remote.refs"]))?;
        pull::sync(
            &self.plan.delivery.root,
            &[&self.plan.delivery.branch, &self.plan.delivery.projection],
        )
        .await
        .map_err(|error| unavailable(&error, "remote branch synchronization", &["remote.refs"]))?;
        let observed = self.observe().await?;
        let validation = delivery::revalidate::<Plumb>(
            self.estate,
            &self.plan,
            (&observed.snapshot, observed.observed),
            check,
        )
        .await;
        let ready = match validation {
            Ok(ready) => ready,
            Err(error) => {
                if error.code() == "concord.delivery.guard"
                    || error
                        .details()
                        .is_some_and(|details| details["stage"] == "delivery kernel")
                {
                    settle::refs(
                        &self.plan.delivery.preparation(),
                        Some(error.code()),
                        "Git refs after kernel refusal",
                    )
                    .await?;
                }
                return Err(self.narrative(error, &observed));
            }
        };
        settle::exact(&ready.preparation).await?;
        Ok(ready)
    }

    async fn attach(&self, pull: &pull::Pull, revision: i64) -> Result<i64> {
        let status = self.estate.status(&self.plan.issue).await?;
        let reference = adaptor::reference(&self.plan.delivery.repository, pull.number)?;
        if status.references.iter().any(|held| held == &reference) {
            return Ok(self.estate.issue(&self.plan.issue).await?.revision);
        }
        if !status.references.is_empty() {
            return Err(Error::typed(
                "concord.delivery.reference",
                "Member already carries a different pull coordinate",
            ));
        }
        self.estate
            .refer(&Declaration {
                issue: self.plan.issue.clone(),
                provider: reference.provider,
                owner: reference.owner,
                repository: reference.repository,
                number: pull.number,
                revision,
            })
            .await
    }
}
