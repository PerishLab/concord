use super::super::{Estate, Proof};
use super::Worktree;
use super::authority::Authorities;
use crate::estate::Scope;
use crate::{Error, Reference, Result, claim, git};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[path = "diagnostics.rs"]
pub mod diagnostics;
#[path = "../delivery/engine.rs"]
mod engine;
#[path = "../delivery/execution.rs"]
pub mod execution;
#[path = "../delivery/gate.rs"]
mod gate;
#[path = "../delivery/manual.rs"]
mod manual;
#[path = "../delivery/model.rs"]
mod model;
#[path = "../delivery/process.rs"]
mod process;

pub use manual::Review;
pub use model::{Authority, Candidate, Check, Mode, Preparation};

pub use super::authority::delivery::{Resume, recall, resume};
pub use super::proof::delivery::{Completion, Settlement};

pub const SCHEMA: &str = "concord.issue-member-delivery/v7";
pub const READY: &str = "concord.issue-member-delivery-ready/v6";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub authority: Mode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
    pub issue: super::super::super::Coordinate,
    pub revision: i64,
    pub base: String,
    pub snapshot: plumb::delivery::Snapshot,
    pub observed: u64,
    pub outcome: String,
    pub acceptance: Option<crate::acceptance::Report>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub space: String,
    pub issue: super::super::super::Coordinate,
    pub node: String,
    pub revision: i64,
    pub member: Member,
    pub boundary: Proof,
    pub authority: Authority,
    pub delivery: Candidate,
    pub acceptance: Option<crate::acceptance::Report>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub key: i64,
    pub integration: super::super::Integration,
    pub branch: String,
    pub base: String,
    pub claims: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Validation {
    pub schema: String,
    pub plan: Plan,
    pub preparation: Preparation,
    pub revision: i64,
    pub reference: Option<Reference>,
}

struct Custody {
    issue: super::super::super::Coordinate,
    node: String,
    revision: i64,
    member: Worktree,
    boundary: Proof,
    path: PathBuf,
}

pub async fn prepare<A: Authorities>(estate: &Estate, request: &Request) -> Result<Plan> {
    if (request.authority == Mode::Manual) != request.review.is_some() {
        return Err(Error::typed(
            "concord.delivery.review",
            "governance-manual requires --review; other authorities refuse review input",
        ));
    }
    let context = context(estate, &request.issue, request.revision).await?;
    if let Some(review) = &request.review {
        review.check(&context)?;
    }
    agree(&context, &request.snapshot)?;
    let pull = narrative(&context, request)?;
    let (authority, delivery) = engine::prepare::<A>(&context, request, &pull)?;
    Ok(Plan {
        schema: SCHEMA.to_string(),
        space: estate.identity().to_string(),
        issue: context.issue,
        node: context.node,
        revision: context.revision,
        member: member(&context.member),
        boundary: context.boundary,
        authority,
        delivery,
        acceptance: request.acceptance.clone(),
    })
}

pub async fn revalidate<A: Authorities>(
    estate: &Estate,
    plan: &Plan,
    (snapshot, observed): (&plumb::delivery::Snapshot, u64),
    check: Check,
) -> Result<Validation> {
    let resumed = resume::<A>(estate, plan, snapshot).await?;
    if resumed.released {
        let mut differences = diagnostics::Differences::default();
        differences.record("member.released");
        return Err(differences.stale("before provider mutation"));
    }
    let context = context(estate, &plan.issue, resumed.revision).await?;
    engine::revalidate::<A>(&context, plan, (snapshot, observed), check)?;
    Ok(Validation {
        schema: READY.to_string(),
        plan: plan.clone(),
        preparation: plan.delivery.preparation(),
        revision: resumed.revision,
        reference: resumed.reference,
    })
}

async fn context(
    estate: &Estate,
    issue: &super::super::super::Coordinate,
    revision: i64,
) -> Result<Custody> {
    estate.agreed(Scope::Issue(issue)).await?;
    let anchor = estate.issue(issue).await?;
    diagnostics::revision(revision, anchor.revision, "delivery custody")?;
    let member = estate.member(issue).await?;
    let boundary = member.proof.clone().ok_or_else(|| {
        Error::typed(
            "concord.delivery.boundary",
            "Member has no current Boundary proof",
        )
    })?;
    let path = estate.seat(&anchor)?;
    let source = estate.source(&member)?;
    agreement(&source, &path, &member, &boundary)?;
    Ok(Custody {
        issue: anchor.coordinate,
        node: anchor.node,
        revision: anchor.revision,
        member,
        boundary,
        path,
    })
}

fn agree(context: &Custody, snapshot: &plumb::delivery::Snapshot) -> Result<()> {
    let coordinate = format!(
        "{}/{}#{}",
        context.issue.owner, context.issue.repository, context.issue.number
    );
    let repository = format!("{}/{}", context.issue.owner, context.issue.repository);
    if snapshot.node != context.node || snapshot.repository != repository {
        return Err(issue(coordinate));
    }
    if i64::try_from(snapshot.number).ok() != Some(context.issue.number) {
        return Err(issue(coordinate));
    }
    Ok(())
}

fn issue(coordinate: String) -> Error {
    Error::typed(
        "concord.delivery.issue",
        format!("Issue snapshot does not match execution anchor {coordinate}"),
    )
}

fn narrative(context: &Custody, request: &Request) -> Result<plumb::delivery::Narrative> {
    let outcome = request.outcome.trim();
    if outcome.is_empty() {
        return Err(Error::typed(
            "concord.delivery.outcome",
            "Issue Outcome section is empty",
        ));
    }
    let mut pull = member(&context.member).narrative(&request.snapshot, &context.boundary, outcome);
    let acceptance = request.acceptance.as_ref().map(crate::acceptance::Report::render)
        .unwrap_or_else(|| "## Acceptance\n\nTarget: not adopted. Remaining obligations: review every current Issue condition and record any source, release or consumer evidence it requires before manual closure. Merge alone is not acceptance completion.".into());
    pull.body.push_str(&format!("\n\n{acceptance}"));
    if request.authority == Mode::Wharf {
        pull.body.push_str(&format!(
            "\n\nRepository authority: `{}`\n\nFixed native gate: `python3 -B -m scripts.selfcheck` and `python3 -B -m unittest discover -s tests -t . -q`, with no inherited provider environment. Exact source/tree and Python/Git identities are carried by native candidate evidence; this is not a Plumb Guard proof.",
            gate::AUTHORITY,
        ));
    }
    if let Some(review) = &request.review {
        pull.body.push_str(&review.render()?);
    }
    Ok(pull)
}

impl Plan {
    pub fn outcome(&self, observed: &str) -> bool {
        crate::acceptance::sections(&self.delivery.pull.body)
            .get("outcome")
            .is_some_and(|prepared| prepared != observed.trim())
    }
}

impl Member {
    fn narrative(
        &self,
        snapshot: &plumb::delivery::Snapshot,
        boundary: &Proof,
        outcome: &str,
    ) -> plumb::delivery::Narrative {
        let coordinate = format!("{}#{}", snapshot.repository, snapshot.number);
        let claims = self
            .claims
            .iter()
            .map(|path| format!("- `{path}`"))
            .collect::<Vec<_>>()
            .join("\n");
        plumb::delivery::Narrative {
            title: snapshot.title.clone(),
            body: format!(
                "Refs {coordinate}\n\n## Outcome\n\n{outcome}\n\n## Change\n\nThe Issue Member contributes `{}` from branch `{}`.\n\n## Verification\n\nBoundary `{}` proves commit `{}` under `{}`.\n\n## Boundary\n\n{claims}",
                boundary.head, self.branch, boundary.key, boundary.head, boundary.plumb,
            ),
        }
    }
}

pub(super) fn agreement(
    source: &Path,
    path: &Path,
    member: &Worktree,
    proof: &Proof,
) -> Result<()> {
    if !git::at(source).registered(path)? {
        return Err(Error::typed(
            "concord.member.disagreement",
            "Member worktree is not registered by its source repository",
        ));
    }
    if git::at(path).branch()? != member.branch {
        return Err(Error::typed(
            "concord.member.disagreement",
            "Member worktree is not on its declared branch",
        ));
    }
    if !git::at(path).clean()? {
        return Err(Error::typed(
            "concord.member.dirty",
            "Member worktree is not clean",
        ));
    }
    let head = git::at(path).head()?;
    let digest = claim::digest(&member.claims);
    if let Some(reason) = proof.stale(&head, &digest) {
        let mut differences = diagnostics::Differences::default();
        differences.compare(
            "boundary.proof",
            proof.schema.as_str(),
            plumb::boundary::SCHEMA,
        );
        differences.compare("boundary.proof", proof.plumb.as_str(), crate::PLUMB);
        differences.compare("boundary.claim", &proof.claim, &digest);
        differences.compare("source.commit", &proof.head, &head);
        if proof.head != head {
            match (git::at(path).tree(&proof.head), git::at(path).tree(&head)) {
                (Ok(prepared), Ok(current)) => {
                    differences.compare("source.tree", &prepared, &current)
                }
                _ => differences.miss(&["source.tree"]),
            }
        }
        let diagnostic = differences.refuse("concord.delivery.boundary", "Boundary proof");
        return Err(Error::detailed(
            diagnostic.code(),
            format!("{reason}; {}", diagnostic.message()),
            diagnostic
                .details()
                .cloned()
                .expect("delivery diagnostic details"),
        ));
    }
    Ok(())
}

pub(super) fn member(member: &Worktree) -> Member {
    Member {
        key: member.key,
        integration: member.integration.clone(),
        branch: member.branch.clone(),
        base: member.base.clone(),
        claims: member.claims.clone(),
    }
}

fn refused(refusal: plumb::landing::Refusal) -> Error {
    if refusal.kind == "stale" {
        let mut differences = diagnostics::Differences::default();
        differences.miss(&["kernel.revalidation"]);
        return differences.stale("delivery kernel");
    }
    Error::typed(
        format!("concord.delivery.{}", refusal.kind),
        refusal.message,
    )
}
