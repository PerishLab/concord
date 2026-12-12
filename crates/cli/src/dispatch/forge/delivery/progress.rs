use super::adaptor;
use crate::dispatch::Completion;
use concord_core::Result;
use concord_core::delivery::{Plan, Resume, diagnostics::Differences};

pub(super) fn pending(plan: &Plan, pull: i64, output: bool) -> Result<Completion> {
    crate::dispatch::emit(
        serde_json::json!({
            "schema": "concord.issue-delivery-pending/v1",
            "status": "pending",
            "issue": plan.issue,
            "candidate": plan.delivery.candidate,
            "pull": adaptor::reference(&plan.delivery.repository, pull)?,
            "cookbook": "concord.delivery.pending",
        }),
        output,
    )?;
    Ok(Completion::Pending)
}

pub(super) fn active(resumed: &Resume) -> Result<()> {
    if resumed.released {
        let mut differences = Differences::default();
        differences.record("member.released");
        return Err(differences.stale("provider mutation after Member release"));
    }
    Ok(())
}
