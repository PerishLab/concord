use concord_core::Result;
use concord_core::delivery::{Preparation, diagnostics::Differences};
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum State {
    Open,
    Closed,
    Merged,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Commit {
    pub oid: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    pub id: String,
    pub number: i64,
    pub url: String,
    pub state: State,
    #[serde(rename = "baseRefName")]
    pub base: String,
    #[serde(rename = "headRefOid")]
    pub head: String,
    #[serde(rename = "mergeCommit")]
    pub merge: Option<Commit>,
    #[serde(rename = "mergedAt")]
    pub merged: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated: String,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Report {
    pub pull: Pull,
    pub candidate: String,
}

pub(crate) fn contract(pull: &Pull, preparation: &Preparation, repository: &str) -> Result<()> {
    let mut differences = Differences::default();
    super::identity::compare(&mut differences, pull, repository);
    differences.compare("pull.base", &preparation.base, &pull.base);
    differences.compare("pull.head", &preparation.candidate, &pull.head);
    differences.compare("pull.narrative.title", &preparation.title, &pull.title);
    differences.compare("pull.narrative.body", &preparation.body, &pull.body);
    if pull.updated.is_empty() {
        differences.miss(&["pull.updated"]);
    }
    if pull.state == State::Merged {
        if pull.merge.is_none() {
            differences.miss(&["pull.merge_commit"]);
        }
        if pull.merged.is_none() {
            differences.miss(&["pull.merged_at"]);
        }
    } else {
        differences.compare("pull.merge_commit", &false, &pull.merge.is_some());
        differences.compare("pull.merged_at", &false, &pull.merged.is_some());
    }
    if differences.empty() {
        return Ok(());
    }
    Err(differences.stale("pull readback"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rollup {
    #[serde(rename = "statusCheckRollup")]
    rollup: Vec<Check>,
}

#[derive(Deserialize)]
#[serde(tag = "__typename")]
enum Check {
    #[serde(rename = "CheckRun")]
    Run {
        name: String,
        status: String,
        conclusion: Option<String>,
        #[serde(rename = "detailsUrl", default)]
        url: Option<String>,
    },
    #[serde(rename = "StatusContext")]
    Status {
        context: String,
        state: String,
        #[serde(rename = "targetUrl", default)]
        url: Option<String>,
    },
}

#[derive(Debug, Default, Eq, PartialEq)]
pub struct Checks {
    pub pending: Vec<String>,
    pub failed: Vec<String>,
}

impl Rollup {
    pub(crate) fn qualified(self) -> Result<Checks> {
        if self.rollup.iter().all(supported) {
            return Ok(Checks::from(self));
        }
        Err(concord_core::Error::typed(
            "concord.delivery.adaptor",
            "GitHub returned an unsupported check state; inspect checks before preparing or resuming delivery",
        ))
    }
}

fn supported(check: &Check) -> bool {
    match check {
        Check::Run {
            status, conclusion, ..
        } if status == "COMPLETED" => conclusion.as_deref().is_some_and(|value| {
            failed(value) || matches!(value, "SUCCESS" | "NEUTRAL" | "SKIPPED")
        }),
        Check::Run { status, .. } => matches!(
            status.as_str(),
            "QUEUED" | "IN_PROGRESS" | "REQUESTED" | "WAITING" | "PENDING"
        ),
        Check::Status { state, .. } => pending(state) || failed(state) || state == "SUCCESS",
    }
}

impl From<Rollup> for Checks {
    fn from(rollup: Rollup) -> Self {
        let mut checks = Self::default();
        for check in rollup.rollup {
            match check {
                Check::Run { name, status, .. } if status != "COMPLETED" => {
                    checks.pending.push(name)
                }
                Check::Run {
                    name,
                    conclusion: Some(conclusion),
                    url,
                    ..
                } if failed(&conclusion) => checks.failed.push(named(name, url)),
                Check::Status { context, state, .. } if pending(&state) => {
                    checks.pending.push(context)
                }
                Check::Status {
                    context,
                    state,
                    url,
                } if failed(&state) => checks.failed.push(named(context, url)),
                _ => {}
            }
        }
        checks
    }
}

fn named(name: String, url: Option<String>) -> String {
    match url.filter(|url| !url.is_empty()) {
        Some(url) => format!("{name} <{url}>"),
        None => name,
    }
}

fn pending(state: &str) -> bool {
    matches!(state, "PENDING" | "EXPECTED")
}

fn failed(state: &str) -> bool {
    matches!(
        state,
        "FAILURE" | "ERROR" | "TIMED_OUT" | "CANCELLED" | "ACTION_REQUIRED" | "STARTUP_FAILURE"
    )
}

#[cfg(test)]
mod tests {
    use super::{Checks, Commit, Pull, Rollup, State, contract};
    use concord_core::delivery::Preparation;
    use std::path::PathBuf;

    #[test]
    fn decoding() {
        let pull: Pull = serde_json::from_str(
            r#"{"id":"PR_node","number":28,"url":"https://github.com/PerishLab/concord/pull/28","state":"MERGED","baseRefName":"main","headRefOid":"abc","mergeCommit":{"oid":"def"},"mergedAt":"2026-09-29T00:00:00Z","updatedAt":"2026-09-29T00:00:01Z","title":"Deliver","body":"Refs PerishLab/concord#28"}"#,
        )
        .expect("provider Pull");
        assert_eq!(pull.id, "PR_node");
        assert_eq!(pull.head, "abc");
        assert_eq!(pull.state, State::Merged);
    }

    #[test]
    fn exact() {
        let preparation = preparation();
        let pull = pull();
        contract(&pull, &preparation, "PerishLab/concord").expect("exact pull");
        for drifted in [
            Pull {
                head: "other".into(),
                ..pull.clone()
            },
            Pull {
                base: "other".into(),
                ..pull.clone()
            },
            Pull {
                body: "other".into(),
                ..pull.clone()
            },
            Pull {
                url: "https://github.com/Other/concord/pull/28".into(),
                ..pull.clone()
            },
            Pull {
                merge: None,
                ..pull
            },
        ] {
            assert_eq!(
                contract(&drifted, &preparation, "PerishLab/concord")
                    .expect_err("drifted pull")
                    .code(),
                "concord.delivery.stale"
            );
        }
    }

    #[test]
    fn mixed() {
        let changed = Pull {
            base: "changed".into(),
            title: "private title".into(),
            body: "private body".into(),
            merge: None,
            updated: String::new(),
            ..pull()
        };
        let error =
            contract(&changed, &preparation(), "PerishLab/concord").expect_err("pull drift");
        let details = error.details().expect("details");
        assert_eq!(
            details["changed"],
            serde_json::json!(["pull.base", "pull.narrative.title", "pull.narrative.body"])
        );
        assert_eq!(
            details["unobserved"],
            serde_json::json!(["pull.updated", "pull.merge_commit"])
        );
        assert!(!error.message().contains("private"));
    }

    #[test]
    fn observed() {
        let mut current = pull();
        super::super::identity::pull(&current, "PerishLab/concord").unwrap();
        current.id.clear();
        let error = super::super::identity::pull(&current, "PerishLab/concord").unwrap_err();
        assert_eq!(
            error.details().unwrap()["unobserved"],
            serde_json::json!(["pull.identity"])
        );
        assert_eq!(error.details().unwrap()["changed"], serde_json::json!([]));
        current.url = "https://github.com/private-other/concord/pull/28".into();
        let error = super::super::identity::pull(&current, "PerishLab/concord").unwrap_err();
        assert_eq!(
            error.details().unwrap()["changed"],
            serde_json::json!(["pull.url"])
        );
        assert!(!error.message().contains("private-other"));
    }

    fn pull() -> Pull {
        Pull {
            id: "PR_node".into(),
            number: 28,
            url: "https://github.com/PerishLab/concord/pull/28".into(),
            state: State::Merged,
            base: "main".into(),
            head: "candidate".into(),
            merge: Some(Commit {
                oid: "merge".into(),
            }),
            merged: Some("2026-09-29T00:00:00Z".into()),
            updated: "2026-09-29T00:00:01Z".into(),
            title: "Deliver".into(),
            body: "Refs PerishLab/concord#28".into(),
        }
    }

    fn preparation() -> Preparation {
        Preparation {
            root: PathBuf::from("/tmp/member"),
            base: "main".into(),
            target: "target".into(),
            branch: "topic".into(),
            projection: "land/topic".into(),
            source: "source".into(),
            candidate: "candidate".into(),
            title: "Deliver".into(),
            body: "Refs PerishLab/concord#28".into(),
        }
    }

    fn checks(rollup: &str) -> Checks {
        serde_json::from_str::<Rollup>(rollup)
            .expect("rollup")
            .into()
    }

    #[test]
    fn classify() {
        let observed = checks(
            r#"{"statusCheckRollup":[
                {"__typename":"CheckRun","name":"Guard","status":"IN_PROGRESS","conclusion":null},
                {"__typename":"CheckRun","name":"lint","status":"COMPLETED","conclusion":"FAILURE"},
                {"__typename":"CheckRun","name":"test","status":"COMPLETED","conclusion":"SUCCESS"},
                {"__typename":"StatusContext","context":"guard / guard (pull_request)","state":"SUCCESS"},
                {"__typename":"StatusContext","context":"native","state":"PENDING"},
                {"__typename":"StatusContext","context":"probe","state":"ERROR","targetUrl":"https://ci.example/probe"}
            ]}"#,
        );
        assert_eq!(observed.pending, ["Guard", "native"]);
        assert_eq!(
            observed.failed,
            ["lint", "probe <https://ci.example/probe>"]
        );
    }
}
