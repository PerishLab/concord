use super::super::world;
use crate::spawn::{Reply, Request};
use concord_core::acceptance::{Judgment, Marker, Reference, Target, Verification, digest};
use serde_json::{Value, json};

pub(super) struct State {
    pub mode: String,
    pub body: String,
    pub kind: String,
    pub labels: Vec<String>,
    pub comments: Vec<(String, String, String)>,
    pub edited: Option<String>,
    pub updated: String,
    pub closed: bool,
    pub amends: u64,
    pub posts: u64,
    pub closes: u64,
    pub heads: u64,
    pub pages: u64,
    pub manifests: u64,
}

impl State {
    pub fn source(checked: bool, closed: bool) -> Self {
        let body = if checked {
            "## Problem\nBounded change\n## Outcome\nVerified source\n## Acceptance\n- [x] First item\n- [x] Second item\n## Non-goals\nNo distribution\n"
        } else {
            "## Problem\nBounded change\n## Outcome\nVerified source\n## Acceptance\n- [ ] First item\n- [ ] Second item\n## Non-goals\nNo distribution\n"
        };
        let declaration = Marker::Declaration {
            target: Target::Source,
            promise: "Bounded source acceptance".into(),
        }
        .render()
        .unwrap();
        let mut comments = vec![(
            "IC_decl".into(),
            declaration.clone(),
            "2026-09-29T00:00:00Z".into(),
        )];
        if closed {
            let review = Marker::Closure {
                target: Target::Source,
                declaration: Reference {
                    node: "IC_decl".into(),
                    digest: digest(&declaration),
                },
                judgment: Judgment::Satisfied,
                verification: Verification::Manual,
                review: digest(body),
                evidence: vec!["https://example.org/source".into()],
                remaining: vec![],
                release: None,
            }
            .render()
            .unwrap();
            comments.push(("IC_close".into(), review, "2026-09-30T00:00:00Z".into()));
        }
        Self {
            mode: "ok".into(),
            body: body.into(),
            kind: "Feature".into(),
            labels: vec!["acceptance:source".into()],
            comments,
            edited: None,
            updated: "2026-09-30T00:00:00Z".into(),
            closed: false,
            amends: 0,
            posts: 0,
            closes: 0,
            heads: 0,
            pages: 0,
            manifests: 0,
        }
    }

    pub fn release(checked: bool) -> Self {
        let mut state = Self::source(checked, false);
        let declaration = Marker::Declaration {
            target: Target::Release,
            promise: "Complete stable release".into(),
        }
        .render()
        .unwrap();
        state.labels = vec!["acceptance:release".into()];
        state.comments = vec![("IC_decl".into(), declaration, "2026-09-29T00:00:00Z".into())];
        state
    }

    pub fn summary(&self) -> Value {
        json!({
            "body": self.body, "closed": self.closed, "amends": self.amends,
            "posts": self.posts, "closes": self.closes, "manifests": self.manifests,
            "comments": self.comments.len(),
        })
    }

    fn amend(&mut self, variables: &Value) -> Reply {
        self.amends += 1;
        if self.mode == "amend-unknown" {
            return Reply::status(500, json!({"message": "amend failed"}));
        }
        let body = variables["input"]["body"].as_str().unwrap().to_owned();
        self.body = body.clone();
        self.edited = Some("2026-10-01T00:00:00Z".into());
        self.updated = "2026-10-01T00:00:00Z".into();
        let issue = json!({"id": "I_issue", "body": body, "state": "OPEN", "repository": {"id": "R_concord"}});
        Reply::json(json!({"data": {"updateIssue": {"issue": issue}}}))
    }

    fn comment(&mut self, variables: &Value) -> Reply {
        self.posts += 1;
        let body = variables["body"].as_str().unwrap().to_owned();
        if self.mode == "comment-unknown" {
            return Reply::status(500, json!({"message": "comment unknown"}));
        }
        let index = self.comments.len() + 1;
        let node = format!("IC_post_{index}");
        let created = "2026-10-02T00:00:00Z".to_owned();
        self.comments
            .push((node.clone(), body.clone(), created.clone()));
        self.updated = created.clone();
        if self.mode == "drift-after-comment" {
            self.labels.push("needs:revalidation".into());
        }
        let entry = json!({
            "id": node,
            "url": format!("https://github.com/PerishLab/concord/issues/83#issuecomment-{index}"),
            "body": body, "created": created, "updated": created,
        });
        let added = json!({"subject": {"id": "I_issue"}, "commentEdge": {"node": entry}});
        Reply::json(json!({"data": {"addComment": added}}))
    }

    fn close(&mut self) -> Reply {
        self.closes += 1;
        if self.mode == "close-unknown" {
            self.closed = true;
            return Reply::status(500, json!({"message": "close unknown"}));
        }
        self.closed = true;
        self.updated = "2026-10-03T00:00:00Z".into();
        let issue = json!({"id": "I_issue", "state": "CLOSED", "reason": "COMPLETED", "repository": {"id": "R_concord"}});
        Reply::json(json!({"data": {"closeIssue": {"issue": issue}}}))
    }

    fn issue(&self) -> Value {
        let labels = self
            .labels
            .iter()
            .map(|name| json!({"name": name}))
            .collect::<Vec<_>>();
        let rows = self
            .comments
            .iter()
            .enumerate()
            .map(|(index, (node, body, _))| world::entry(node, body, index + 1))
            .collect::<Vec<_>>();
        json!({
            "id": "I_issue", "number": 83, "title": "Settle",
            "url": "https://github.com/PerishLab/concord/issues/83",
            "state": if self.closed { "CLOSED" } else { "OPEN" },
            "reason": if self.closed { json!("COMPLETED") } else { Value::Null },
            "writable": true, "kind": {"name": self.kind}, "repository": {"id": "R_concord"},
            "body": self.body, "updated": self.updated,
            "labels": world::connection(labels, None, self.labels.len()),
            "comments": world::connection(rows, None, self.comments.len()),
        })
    }

    fn head(&mut self) -> Reply {
        self.heads += 1;
        if self.mode == "drift-before-amend" && self.heads >= 3 {
            self.body.push_str("\nConcurrent edit\n");
            self.updated = "2026-10-01T00:00:00Z".into();
        }
        let repository = json!({"nameWithOwner": "PerishLab/concord", "issue": self.issue()});
        Reply::json(json!({"data": {"repository": repository}}))
    }

    fn relations(&self) -> Reply {
        let mut issue = self.issue();
        issue["children"] = world::connection(vec![], None, 0);
        let blocked =
            self.mode == "blocker" || (self.mode == "blocker-after-amend" && self.amends > 0);
        let blockers = if blocked {
            vec![json!({"id": "I_blocker", "state": "OPEN"})]
        } else {
            vec![]
        };
        let count = blockers.len();
        issue["blockers"] = world::connection(blockers, None, count);
        let repository =
            json!({"id": "R_concord", "nameWithOwner": "PerishLab/concord", "issue": issue});
        Reply::json(json!({"data": {"repository": repository}}))
    }

    fn freshness(&self, variables: &Value) -> Reply {
        let mut issue = self.issue();
        issue["edited"] = self
            .edited
            .as_ref()
            .map_or(Value::Null, |stamp| json!(stamp));
        issue["list"] = world::connection(vec![], None, 0);
        let origin = json!({"id": "I_issue", "repository": {"id": "R_concord"}});
        let find = |id: &str| {
            let (index, (node, body, created)) = self
                .comments
                .iter()
                .enumerate()
                .find(|(_, (node, _, _))| node == id)
                .unwrap();
            json!({
                "id": node, "body": body,
                "url": format!("https://github.com/PerishLab/concord/issues/83#issuecomment-{}", index + 1),
                "created": created, "updated": created, "edited": null, "issue": origin,
            })
        };
        let declaration = find(variables["declaration"].as_str().unwrap());
        let closure = find(variables["closure"].as_str().unwrap());
        let repository =
            json!({"id": "R_concord", "nameWithOwner": "PerishLab/concord", "issue": issue});
        Reply::json(
            json!({"data": {"repository": repository, "declaration": declaration, "closure": closure}}),
        )
    }

    pub(super) fn handle(&mut self, request: Request) -> Reply {
        let query = request.query();
        let variables = request.variables();
        if query.starts_with("mutation RunsealAmend") {
            return self.amend(&variables);
        }
        if query.contains("addComment") {
            return self.comment(&variables);
        }
        if query.starts_with("mutation RunsealClose") {
            return self.close();
        }
        if query.starts_with("query RunsealIssue") {
            return self.head();
        }
        if query.contains("object(expression:") {
            self.manifests += 1;
            let repository = json!({"id": "R_concord", "object": null});
            return Reply::json(json!({"data": {"repository": repository}}));
        }
        if query.contains("children:subIssues") {
            return self.relations();
        }
        if query.contains("timelineItems") {
            return self.freshness(&variables);
        }
        self.pages += 1;
        if self.mode == "needs-before-comment"
            && self.pages >= 5
            && !self.labels.iter().any(|name| name == "needs:revalidation")
        {
            self.labels.push("needs:revalidation".into());
        }
        let repository =
            json!({"id": "R_concord", "nameWithOwner": "PerishLab/concord", "issue": self.issue()});
        Reply::json(json!({"data": {"repository": repository}}))
    }
}
