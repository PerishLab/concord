use crate::Error;
use serde_json::json;

pub const INSPECT: &str = "inspect the current Issue with `concord issue brief`, the local Member with `concord member status`, and any existing pull and refs in the provider";
pub const PREPARE: &str = "after checking current facts and resolving the differences, use `concord issue delivery prepare` with the selected authority and current Issue revision";
pub const READBACK: &str = "recover the missing observation and reconcile any prior provider action before choosing the next step";

#[derive(Default)]
pub struct Differences {
    changed: Vec<&'static str>,
    unobserved: Vec<&'static str>,
}

impl Differences {
    pub fn compare<T: PartialEq + ?Sized>(
        &mut self,
        field: &'static str,
        expected: &T,
        current: &T,
    ) {
        if expected != current {
            self.record(field);
        }
    }

    pub fn record(&mut self, field: &'static str) {
        if !self.changed.contains(&field) {
            self.changed.push(field);
        }
    }

    pub fn snapshot(
        &mut self,
        expected: &plumb::delivery::Snapshot,
        current: &plumb::delivery::Snapshot,
    ) {
        self.compare("issue.identity", &expected.node, &current.node);
        self.compare("issue.identity", &expected.repository, &current.repository);
        self.compare("issue.identity", &expected.number, &current.number);
        self.compare("issue.url", &expected.url, &current.url);
        self.compare("issue.narrative.title", &expected.title, &current.title);
        self.compare("issue.state", &expected.state, &current.state);
        self.compare("issue.type", &expected.kind, &current.kind);
        self.compare("issue.updated", &expected.updated, &current.updated);
        self.compare("issue.parent", &expected.parent, &current.parent);
        self.compare("issue.sub_issues", &expected.children, &current.children);
        self.compare("issue.blocked_by", &expected.blockers, &current.blockers);
        self.compare("issue.blocking", &expected.blocking, &current.blocking);
    }

    pub fn empty(&self) -> bool {
        self.changed.is_empty() && self.unobserved.is_empty()
    }

    pub fn changed(&self) -> bool {
        !self.changed.is_empty()
    }

    pub fn miss(&mut self, fields: &[&'static str]) {
        self.unobserved.extend_from_slice(fields);
    }

    pub fn stale(self, stage: &str) -> Error {
        self.refuse("concord.delivery.stale", stage)
    }

    pub fn refuse(self, code: &str, stage: &str) -> Error {
        let mut message = format!("Delivery recheck at {stage}.");
        if self.changed() {
            message.push_str(&format!(" Changed fields are {}.", self.changed.join(", ")));
        }
        if !self.unobserved.is_empty() {
            message.push_str(&format!(
                " Unobserved fields are {}.",
                self.unobserved.join(", ")
            ));
        }
        let next = if self.unobserved.is_empty() {
            PREPARE
        } else {
            READBACK
        };
        message.push_str(&format!(" To diagnose, {INSPECT}. Then {next}."));
        Error::detailed(
            code,
            message,
            json!({
                "stage": stage,
                "changed": self.changed,
                "unobserved": self.unobserved,
                "inspect": INSPECT,
                "next": next,
            }),
        )
    }
}

pub(in crate::estate::work::issue) fn custody(
    differences: &mut Differences,
    expected_member: &super::Member,
    expected_proof: &crate::estate::Proof,
    held: &super::Worktree,
) {
    differences.compare("member.identity", &expected_member.key, &held.key);
    differences.compare(
        "integration.registration",
        &expected_member.integration,
        &held.integration,
    );
    differences.compare("member.branch", &expected_member.branch, &held.branch);
    differences.compare("member.base", &expected_member.base, &held.base);
    differences.compare("member.claim", &expected_member.claims, &held.claims);
    if let Some(proof) = held.proof.as_ref() {
        differences.compare("source.commit", &expected_proof.head, &proof.head);
        differences.compare("boundary.base", &expected_proof.base, &proof.base);
        differences.compare("boundary.claim", &expected_proof.claim, &proof.claim);
        differences.compare("boundary.proof", &expected_proof.key, &proof.key);
        differences.compare("boundary.proof", &expected_proof.schema, &proof.schema);
        differences.compare("boundary.proof", &expected_proof.plumb, &proof.plumb);
    } else {
        differences.record("boundary.present");
    }
}

pub(in crate::estate::work::issue) fn revision(
    expected: i64,
    current: i64,
    stage: &str,
) -> crate::Result<()> {
    if expected == current {
        return Ok(());
    }
    let mut differences = Differences::default();
    differences.compare("issue.revision", &expected, &current);
    Err(differences.refuse("concord.issue.stale", stage))
}
