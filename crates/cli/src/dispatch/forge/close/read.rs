use super::{fault, model::Observation};
use crate::dispatch::acceptance::Snapshot;
use crate::dispatch::forge::github::lifecycle;
use crate::grammar::close::Observe;
use concord_core::{Coordinate, Result};

pub(super) struct Detailed {
    pub observation: Observation,
    pub body: String,
    pub snapshot: Snapshot,
}

pub(super) struct Reader<'a> {
    pub observe: &'a Observe,
    pub coordinate: Coordinate,
}

impl Reader<'_> {
    pub async fn observe(&self) -> Result<Observation> {
        self.inspect().await.map(|detailed| detailed.observation)
    }

    pub async fn inspect(&self) -> Result<Detailed> {
        let before = lifecycle::read(self.observe, &self.coordinate).await?;
        before.issue.ordinary()?;
        let args = crate::grammar::acceptance::Observe {
            issue: self.observe.issue.clone(),
            timeout: self.observe.timeout,
            pages: usize::from(self.observe.pages),
        };
        let reviewed = crate::dispatch::acceptance::review(&args).await?;
        let after = lifecycle::read(self.observe, &self.coordinate).await?;
        if before != after
            || reviewed.repository() != after.issue.repository
            || !reviewed.current(&after.issue.node, &after.issue.kind, &after.body)
        {
            return Err(fault(
                "changed",
                "Issue and acceptance basis changed during closure observation",
            ));
        }
        let snapshot = reviewed.snapshot().clone();
        Ok(Detailed {
            observation: Observation {
                issue: after.issue,
                labels: reviewed.labels().to_vec(),
                acceptance: reviewed.evaluation,
            },
            body: after.body,
            snapshot,
        })
    }

    pub async fn head(&self) -> Result<lifecycle::Observed> {
        lifecycle::read(self.observe, &self.coordinate).await
    }

    pub async fn amend(&self, issue: &super::model::Issue, body: &str) -> Result<()> {
        lifecycle::amend(self.observe, issue, body).await
    }

    pub async fn close(&self, issue: &super::model::Issue) -> Result<()> {
        lifecycle::close(self.observe, issue).await
    }
}
