use super::super::adaptor;
use super::Flow;
use concord_core::delivery::diagnostics::Differences;
use concord_core::{Error, Result};
use serde_json::json;

impl Flow<'_> {
    pub(super) async fn observe(&self) -> Result<adaptor::Observation> {
        adaptor::integration(&self.plan.member.integration).await?;
        let observed = adaptor::observe(self.timeout, &self.plan.issue)
            .await
            .map_err(|error| match error.code() {
                "concord.issue.needs"
                | "concord.delivery.outcome"
                | "concord.acceptance.target" => error,
                _ => unavailable(
                    &error,
                    "Issue observation",
                    &["issue.snapshot", "issue.acceptance"],
                ),
            })?;
        if observed.acceptance != self.plan.acceptance {
            let mut differences = Differences::default();
            differences.snapshot(&self.plan.delivery.issue, &observed.snapshot);
            let expected = self.plan.acceptance.as_ref();
            let current = observed.acceptance.as_ref();
            differences.compare(
                "issue.narrative.acceptance",
                &expected.map(|report| (&report.promise, &report.checklist)),
                &current.map(|report| (&report.promise, &report.checklist)),
            );
            differences.compare(
                "issue.acceptance",
                &expected.map(|report| &report.evaluation),
                &current.map(|report| &report.evaluation),
            );
            if self.plan.outcome(&observed.outcome) {
                differences.record("issue.narrative.outcome");
            }
            return Err(differences.refuse("concord.acceptance.changed", "Issue acceptance"));
        }
        Ok(observed)
    }

    pub(super) fn narrative(&self, error: Error, observed: &adaptor::Observation) -> Error {
        let Some(mut details) = error
            .details()
            .filter(|details| details["stage"] == "plan contract")
            .cloned()
        else {
            return error;
        };
        if !self.plan.outcome(&observed.outcome) {
            return error;
        }
        if let Some(changed) = details["changed"].as_array_mut() {
            changed.push(json!("issue.narrative.outcome"));
        }
        Error::detailed(
            error.code(),
            format!(
                "The field issue.narrative.outcome changed. {}",
                error.message()
            ),
            details,
        )
    }
}

pub(super) fn unavailable(error: &Error, stage: &str, fields: &[&'static str]) -> Error {
    let mut differences = Differences::default();
    differences.miss(fields);
    differences.refuse(error.code(), stage)
}
