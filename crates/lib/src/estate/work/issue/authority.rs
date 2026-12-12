use crate::{Error, Result};
use plumb::guard::Authority;
use serde::{Deserialize, Serialize};
use std::path::Path;

type Found = std::result::Result<Authority, String>;

pub trait Authorities {
    fn compiled() -> Found;
    fn stable() -> Found;
}

pub struct Plumb;

impl Authorities for Plumb {
    fn compiled() -> Found {
        Authority::released()
    }

    fn stable() -> Found {
        Authority::stable()
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Warrant {
    pub producer: String,
    pub depot: String,
}

impl Warrant {
    fn of(authority: &Authority) -> Self {
        Self {
            producer: authority.producer().to_string(),
            depot: authority.depot().to_string(),
        }
    }

    fn names(&self, authority: &Authority) -> bool {
        self.producer == authority.producer() && self.depot == authority.depot()
    }
}

pub(super) fn select<A: Authorities>(
    root: &Path,
    commit: &str,
    code: &str,
) -> Result<(Authority, Warrant)> {
    let mut set = Vec::new();
    let mut absent = Vec::new();
    gather(A::compiled(), &mut set, &mut absent);
    let chosen = Authority::among(set.clone(), root, commit).or_else(|_| {
        gather(A::stable(), &mut set, &mut absent);
        Authority::among(set, root, commit).map_err(|error| {
            let message = match undecided(&absent) {
                Some(reason) => format!("{error}; {reason}; retry once it is readable"),
                None => error,
            };
            Error::typed(code, message)
        })
    })?;
    let warrant = Warrant::of(&chosen);
    Ok((chosen, warrant))
}

pub(super) fn keep<A: Authorities>(warrant: &Warrant, code: &str) -> Result<Authority> {
    let mut set = Vec::new();
    let mut absent = Vec::new();
    for found in [A::compiled as fn() -> Found, A::stable] {
        gather(found(), &mut set, &mut absent);
        if let Some(authority) = set.iter().find(|authority| warrant.names(authority)) {
            return Ok(authority.clone());
        }
    }
    let named = set
        .iter()
        .map(Authority::producer)
        .collect::<Vec<_>>()
        .join(", ");
    let prepared = format!(
        "plan was prepared under Plumb {} with depot {}",
        warrant.producer, warrant.depot
    );
    let message = match undecided(&absent) {
        Some(reason) => format!(
            "{prepared}; no readable Guard authority names it [{named}] and {reason}; retry once it is readable, or re-guard under the current Plumb if it has moved"
        ),
        None => format!(
            "{prepared}, which is no longer an accepted Guard authority [{named}]; re-guard under the current Plumb and prepare again"
        ),
    };
    Err(Error::typed(code, message))
}

fn gather(found: Found, set: &mut Vec<Authority>, absent: &mut Vec<String>) {
    match found {
        Ok(authority) => set.push(authority),
        Err(error) => absent.push(error),
    }
}

fn undecided(absent: &[String]) -> Option<String> {
    (!absent.is_empty()).then(|| {
        format!(
            "acceptance cannot be decided because a Guard authority could not be read: {}",
            absent.join("; ")
        )
    })
}

pub(super) mod delivery {
    use super::Authorities;
    use crate::estate::{Anchor, Estate, Integration};
    use crate::{Error, Reference, Result, claim};
    use serde::Serialize;

    use super::super::Worktree;
    use super::super::delivery::{
        Plan, SCHEMA, agreement,
        diagnostics::{self, Differences},
    };

    #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
    pub struct Resume {
        pub revision: i64,
        pub reference: Option<Reference>,
        pub released: bool,
    }

    struct Contract<'a> {
        plan: &'a Plan,
        snapshot: &'a plumb::delivery::Snapshot,
        anchor: &'a Anchor,
        integration: &'a Integration,
        estate: &'a Estate,
    }

    pub async fn resume<A: Authorities>(
        estate: &Estate,
        plan: &Plan,
        snapshot: &plumb::delivery::Snapshot,
    ) -> Result<Resume> {
        derive(estate, plan, snapshot, |integration| {
            plan.authority.validate::<A>(integration)
        })
        .await
    }

    pub async fn recall(
        estate: &Estate,
        plan: &Plan,
        snapshot: &plumb::delivery::Snapshot,
    ) -> Result<Resume> {
        derive(estate, plan, snapshot, |_| Ok(())).await
    }

    async fn derive(
        estate: &Estate,
        plan: &Plan,
        snapshot: &plumb::delivery::Snapshot,
        authority: impl FnOnce(&Integration) -> Result<()>,
    ) -> Result<Resume> {
        schema(plan)?;
        estate.identify(&plan.space)?;
        estate
            .agreed(crate::estate::Scope::Issue(&plan.issue))
            .await?;
        let anchor = estate.issue(&plan.issue).await?;
        let integration = estate.integration(&plan.issue).await?;
        Contract {
            plan,
            snapshot,
            anchor: &anchor,
            integration: &integration,
            estate,
        }
        .validate()?;
        authority(&integration)?;
        match estate.member(&plan.issue).await {
            Ok(held) => active(estate, plan, &anchor, held).await,
            Err(error) if error.code() == "concord.member.absent" => released(plan, &anchor),
            Err(error) => Err(error),
        }
    }

    async fn active(
        estate: &Estate,
        plan: &Plan,
        anchor: &Anchor,
        held: Worktree,
    ) -> Result<Resume> {
        let path = estate.seat(anchor)?;
        let source = estate.source(&held)?;
        let proof = held.proof.as_ref().ok_or_else(|| {
            let mut differences = Differences::default();
            differences.record("boundary.present");
            differences.refuse("concord.delivery.boundary", "active Member")
        })?;
        agreement(&source, &path, &held, proof)?;
        let mut differences = Differences::default();
        diagnostics::custody(&mut differences, &plan.member, &plan.boundary, &held);
        if differences.changed() {
            return Err(differences.stale("active Member"));
        }
        let references = estate.references(held.key, anchor.key).await?;
        if references.len() > 1 {
            return Err(Error::typed(
                "concord.delivery.reference",
                "Member carries more than one pull coordinate",
            ));
        }
        let reference = references.into_iter().next();
        let replay = anchor.revision == plan.revision + 1 && reference.is_some();
        if anchor.revision != plan.revision && !replay {
            diagnostics::revision(plan.revision, anchor.revision, "active Member")?;
        }
        Ok(Resume {
            revision: anchor.revision,
            reference,
            released: false,
        })
    }

    fn released(plan: &Plan, anchor: &Anchor) -> Result<Resume> {
        if !matches!(anchor.revision - plan.revision, 1 | 2) {
            let mut differences = Differences::default();
            differences.record("issue.revision");
            return Err(differences.stale("released Member"));
        }
        Ok(Resume {
            revision: anchor.revision,
            reference: None,
            released: true,
        })
    }

    fn schema(plan: &Plan) -> Result<()> {
        if plan.schema == SCHEMA {
            return Ok(());
        }
        Err(Error::typed(
            "concord.delivery.schema",
            format!("delivery plan schema {} is not {SCHEMA}", plan.schema),
        ))
    }

    impl Contract<'_> {
        fn validate(&self) -> Result<()> {
            let repository = self.integration.repository.identity();
            let path = self.estate.seat(self.anchor)?;
            let mut differences = Differences::default();
            let plan = self.plan;
            differences.compare("issue.identity", &plan.node, &self.anchor.node);
            differences.compare("issue.identity", &plan.issue, &self.anchor.coordinate);
            differences.compare(
                "integration.registration",
                &plan.member.integration,
                self.integration,
            );
            differences.snapshot(&plan.delivery.issue, self.snapshot);
            differences.compare(
                "delivery.repository",
                &plan.delivery.repository,
                &repository,
            );
            differences.compare("member.path", &plan.delivery.root, &path);
            differences.compare("base.branch", &plan.delivery.base, &self.integration.branch);
            differences.compare("member.branch", &plan.delivery.branch, &plan.member.branch);
            differences.compare("source.commit", &plan.delivery.source, &plan.boundary.head);
            if plan.delivery.pull.title != plan.delivery.issue.title {
                differences.compare(
                    "pull.narrative.title",
                    &plan.delivery.pull.title,
                    &self.snapshot.title,
                );
            }
            differences.compare(
                "boundary.claim",
                &plan.boundary.claim,
                &claim::digest(&plan.member.claims),
            );
            if differences.changed() {
                return Err(differences.stale("plan contract"));
            }
            Ok(())
        }
    }
}
