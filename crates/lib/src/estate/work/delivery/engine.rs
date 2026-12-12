use super::super::authority::{self, Authorities};
use super::diagnostics::Differences;
use super::{
    Authority, Candidate, Check, Custody, Mode, Plan, Request, gate, manual, model, refused,
};
use crate::Result;
use plumb::delivery::native::{self, Evidence, Gate, Identity, Scope};
use plumb::landing::Refusal;
use std::cell::RefCell;

#[locus::trace(with = plumb::observation::view())]
pub(super) fn prepare<A: Authorities>(
    context: &Custody,
    request: &Request,
    pull: &plumb::delivery::Narrative,
) -> Result<(Authority, Candidate)> {
    let input = plumb::delivery::Request {
        root: &context.path,
        repository: &request.snapshot.repository,
        issue: &request.snapshot,
        observed: request.observed,
        base: &request.base,
        pull,
    };
    match request.authority {
        Mode::Plumb => {
            let (accepted, warrant) = authority::select::<A>(
                &context.path,
                &context.boundary.head,
                "concord.delivery.authority",
            )?;
            let plan = plumb::delivery::prepare(input, &accepted).map_err(refused)?;
            let authority = Authority::Plumb {
                warrant,
                guard: plan.guard.clone(),
            };
            Ok((authority, plan.into()))
        }
        Mode::Manual => {
            let review = request.review.as_ref().expect("review checked");
            review.check(context)?;
            let plan = plumb::delivery::native::prepare(input, &manual::Governance(review))
                .map_err(refused)?;
            let authority = Authority::Manual {
                evidence: plan.evidence.clone(),
                review: review.clone(),
            };
            Ok((authority, plan.into()))
        }
        Mode::Wharf => {
            model::admit(&context.member.integration)?;
            let plan = plumb::delivery::native::prepare(input, &gate::Wharf).map_err(refused)?;
            let authority = Authority::Wharf {
                evidence: plan.evidence.clone(),
            };
            Ok((authority, plan.into()))
        }
    }
}

#[locus::trace(with = plumb::observation::view())]
pub(super) fn revalidate<A: Authorities>(
    context: &Custody,
    plan: &Plan,
    (snapshot, observed): (&plumb::delivery::Snapshot, u64),
    check: Check,
) -> Result<()> {
    let input = plumb::delivery::Request {
        root: &context.path,
        repository: &plan.delivery.repository,
        issue: snapshot,
        observed,
        base: &plan.delivery.base,
        pull: &plan.delivery.pull,
    };
    match &plan.authority {
        Authority::Plumb { warrant, guard } => {
            let accepted = authority::keep::<A>(warrant, "concord.delivery.authority")?;
            plumb::delivery::revalidate(input, &plan.delivery.guard(guard), &accepted)
                .map_err(refused)?;
        }
        Authority::Manual { evidence, review } => {
            review.check(context)?;
            recheck(
                input,
                &plan.delivery.native(evidence),
                manual::Governance(review),
                check,
            )?;
        }
        Authority::Wharf { evidence } => {
            model::admit(&context.member.integration)?;
            recheck(input, &plan.delivery.native(evidence), gate::Wharf, check)?;
        }
    }
    Ok(())
}

fn recheck(
    input: plumb::delivery::Request<'_>,
    expected: &native::Plan,
    gate: impl Gate + Identity,
    check: Check,
) -> Result<()> {
    let observed = Recorder {
        gate,
        expected,
        differences: RefCell::new(Differences::default()),
    };
    let result = match check {
        Check::Execute => native::revalidate(input, expected, &observed),
        Check::Confirm => native::confirm(input, expected, &observed),
    };
    result.map(|_| ()).map_err(|error| {
        if error.kind != "stale" {
            return refused(error);
        }
        let mut differences = observed.differences.into_inner();
        if !differences.changed() {
            differences.miss(&["native.revalidation"]);
        }
        differences.stale("native gate")
    })
}

struct Recorder<'a, G> {
    gate: G,
    expected: &'a native::Plan,
    differences: RefCell<Differences>,
}

impl<G> Recorder<'_, G> {
    fn record(&self, scope: &Scope<'_>, evidence: &Evidence) {
        let mut differences = self.differences.borrow_mut();
        let expected = self.expected;
        differences.compare("source.commit", expected.source.as_str(), scope.source);
        differences.compare("base.commit", expected.target.as_str(), scope.target);
        differences.compare("source.tree", expected.evidence.tree.as_str(), scope.tree);
        differences.compare(
            "native.evidence",
            &expected.evidence.authority,
            &evidence.authority,
        );
        differences.compare(
            "native.evidence",
            &expected.evidence.digest,
            &evidence.digest,
        );
        differences.compare(
            "native.evidence.source",
            &expected.evidence.source,
            &evidence.source,
        );
    }
}

impl<G: Gate> Gate for Recorder<'_, G> {
    fn verify(&self, scope: &Scope<'_>) -> std::result::Result<Evidence, Refusal> {
        let evidence = self.gate.verify(scope)?;
        self.record(scope, &evidence);
        Ok(evidence)
    }
}

impl<G: Identity> Identity for Recorder<'_, G> {
    fn identify(&self, scope: &Scope<'_>) -> std::result::Result<Evidence, Refusal> {
        let evidence = self.gate.identify(scope)?;
        self.record(scope, &evidence);
        Ok(evidence)
    }
}
