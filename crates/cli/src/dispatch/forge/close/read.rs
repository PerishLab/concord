use super::{fault, model::Observation};
use crate::args::close::Observe;
use crate::dispatch::acceptance::Snapshot;
use crate::dispatch::forge::github::lifecycle;
use concord_core::{Coordinate, Result};

pub(super) struct Detailed {
    pub observation: Observation,
    pub body: String,
    pub snapshot: Snapshot,
}

pub(super) struct Reader<'a> {
    pub args: &'a Observe,
    pub coordinate: Coordinate,
}

impl Reader<'_> {
    pub async fn observe(&self) -> Result<Observation> {
        self.inspect().await.map(|detailed| detailed.observation)
    }

    pub async fn inspect(&self) -> Result<Detailed> {
        let before = lifecycle::read(self.args, &self.coordinate).await?;
        before.issue.ordinary()?;
        let args = crate::args::acceptance::Observe {
            issue: self.args.issue.clone(),
            timeout: self.args.timeout,
            pages: usize::from(self.args.pages),
        };
        let reviewed = crate::dispatch::acceptance::review(&args).await?;
        let after = lifecycle::read(self.args, &self.coordinate).await?;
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
        lifecycle::read(self.args, &self.coordinate).await
    }

    pub async fn amend(&self, issue: &super::model::Issue, body: &str) -> Result<()> {
        lifecycle::amend(self.args, issue, body).await
    }

    pub async fn close(&self, issue: &super::model::Issue) -> Result<()> {
        lifecycle::close(self.args, issue).await
    }
}
