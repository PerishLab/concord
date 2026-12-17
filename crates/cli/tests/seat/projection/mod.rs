#[cfg(unix)]
mod arrange;
#[cfg(unix)]
mod confirmation;
#[cfg(unix)]
mod managed;
#[cfg(unix)]
mod management;
mod observed;
#[cfg(unix)]
mod planning;
mod project;
#[cfg(unix)]
mod snapshot;
mod survey;

mod handoff;
pub(super) mod unix {
    use super::super::spawn::{self, Reply, Request, Server};
    use serde_json::{Value, json};
    use std::path::Path;
    use std::process::Output;

    pub(crate) const PLUMB: &str = "[release]\nauthority = \"https://releases.plumb.perish.uk\"\n";

    #[test]
    fn projections() {
        let fixture = tempfile::tempdir().expect("fixture");
        success(fixture.path(), &["issue", "bootstrap"]);
        let server = serve(Some(PLUMB));
        let brief = attached(
            fixture.path(),
            &server,
            &[
                "issue",
                "brief",
                "PerishLab/concord#27",
                "--page-size",
                "1",
                "--blocking-after",
                "exact-cursor",
            ],
        );
        assert_eq!(brief["brief"]["schema"], "concord.issue-brief/v1");
        assert_eq!(brief["brief"]["kind"], "Feature");
        assert_eq!(
            brief["brief"]["blocking"]["requested_after"],
            "exact-cursor"
        );
        assert_eq!(brief["brief"]["pulls"]["nodes"][0]["number"], 32);

        let graph = attached(
            fixture.path(),
            &server,
            &["issue", "graph", "PerishLab/concord#27", "--max-nodes", "4"],
        );
        assert_eq!(graph["graph"]["schema"], "concord.issue-graph/v1");
        assert_eq!(graph["graph"]["complete"], true);
        assert_eq!(graph["graph"]["nodes"].as_array().expect("nodes").len(), 1);

        let ready = attached(
            fixture.path(),
            &server,
            &["issue", "ready", "PerishLab/concord#27"],
        );
        assert_eq!(ready["readiness"]["schema"], "concord.issue-readiness/v1");
        assert_eq!(ready["readiness"]["ready"], true);
        assert_eq!(ready["readiness"]["checks"]["acceptance_total"], 1);
        assert_eq!(
            ready["readiness"]["distribution_evidence"][0],
            "https://releases.plumb.perish.uk/v1/releases/stable/v1/distribution.json"
        );
        assert_eq!(
            ready["readiness"]["distribution_evidence"]
                .as_array()
                .expect("evidence")
                .len(),
            1
        );
        unavailable(fixture.path());
        withheld(fixture.path(), None, "concord.issue.projection.provider");
        let invalid = "[release]\nauthority = \"http://releases.plumb.perish.uk/\"\n";
        withheld(
            fixture.path(),
            Some(invalid),
            "concord.issue.projection.declaration",
        );
    }

    fn withheld(space: &Path, declaration: Option<&str>, code: &str) {
        let server = serve(declaration);
        let ready = raw(
            space,
            Some(&server),
            &["issue", "ready", "PerishLab/concord#27"],
        );
        assert!(!ready.status.success());
        assert!(String::from_utf8_lossy(&ready.stderr).contains(code));
    }

    fn unavailable(space: &Path) {
        let server = Server::start(|_| Reply::status(403, json!({"message": "forbidden"})));
        let brief = raw(
            space,
            Some(&server),
            &["issue", "brief", "PerishLab/concord#27"],
        );
        assert!(!brief.status.success());
        assert!(
            String::from_utf8_lossy(&brief.stderr).contains("concord.issue.projection.provider")
        );
        let graph = attached(space, &server, &["issue", "graph", "PerishLab/concord#27"]);
        assert_eq!(graph["graph"]["complete"], false);
        assert_eq!(graph["graph"]["diagnostics"][0]["code"], "provider");
        assert!(
            graph["graph"]["nodes"]
                .as_array()
                .expect("nodes")
                .is_empty()
        );
    }

    #[test]
    fn quiet() {
        let fixture = tempfile::tempdir().expect("fixture");
        success(fixture.path(), &["issue", "bootstrap"]);
        let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let server = gated(&hits);
        let output = raw(
            fixture.path(),
            Some(&server),
            &["issue", "brief", "PerishLab/concord#27"],
        );
        assert!(!output.status.success());
        let error: serde_json::Value =
            serde_json::from_slice(&output.stderr).expect("JSON refusal");
        assert_eq!(error["error"]["code"], "concord.issue.projection.provider");
        let message = error["error"]["message"].as_str().expect("message");
        assert!(message.contains("--github-retry"), "{message}");
        assert!(message.contains("[github] retry"), "{message}");
        let baseline = hits.load(std::sync::atomic::Ordering::SeqCst);
        hits.store(0, std::sync::atomic::Ordering::SeqCst);
        let output = raw(
            fixture.path(),
            Some(&server),
            &[
                "--github-retry",
                "2",
                "issue",
                "brief",
                "PerishLab/concord#27",
            ],
        );
        assert!(!output.status.success());
        let retried = hits.load(std::sync::atomic::Ordering::SeqCst);
        assert!(retried > baseline, "default {baseline} retried {retried}");
    }

    #[test]
    fn retry() {
        let fixture = tempfile::tempdir().expect("fixture");
        success(fixture.path(), &["issue", "bootstrap"]);
        let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let server = recover(&hits);
        let output = raw(
            fixture.path(),
            Some(&server),
            &[
                "--github-retry",
                "1",
                "issue",
                "brief",
                "PerishLab/concord#27",
            ],
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(hits.load(std::sync::atomic::Ordering::SeqCst) > 2);
    }

    fn gated(hits: &std::sync::Arc<std::sync::atomic::AtomicUsize>) -> Server {
        let hits = std::sync::Arc::clone(hits);
        Server::start(move |_| {
            hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Reply::status(502, json!({"message": "bad gateway"}))
        })
    }

    fn recover(hits: &std::sync::Arc<std::sync::atomic::AtomicUsize>) -> Server {
        let hits = std::sync::Arc::clone(hits);
        Server::start(move |request| restored(&hits, request))
    }

    fn restored(hits: &std::sync::Arc<std::sync::atomic::AtomicUsize>, request: Request) -> Reply {
        if hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < 2 {
            return Reply::status(502, json!({"message": "bad gateway"}));
        }
        handle(request, Some(PLUMB))
    }

    pub(crate) fn serve(declaration: Option<&str>) -> Server {
        let declaration = declaration.map(str::to_owned);
        Server::start(move |request| handle(request, declaration.as_deref()))
    }

    pub(super) fn handle(request: Request, declaration: Option<&str>) -> Reply {
        let query = request.query();
        if query.contains("RunsealManifest") {
            return manifest(&request.variables(), declaration);
        }
        if query.contains("RunsealAcceptancePage") || query.contains("RunsealAcceptanceRelations") {
            return Reply::json(strict());
        }
        Reply::json(snapshot())
    }

    fn manifest(variables: &Value, declaration: Option<&str>) -> Reply {
        let Some(declaration) = declaration else {
            return Reply::status(403, json!({"message": "forbidden"}));
        };
        let name = variables["name"].as_str().unwrap_or("");
        let (id, text) = if name == "plumb" {
            ("R_plumb", declaration)
        } else {
            ("R_concord", "[package]\nname = \"concord\"\n")
        };
        let object = json!({"oid": "a1b2c3", "text": text});
        let repository = json!({"id": id, "object": object});
        Reply::json(json!({"data": {"repository": repository}}))
    }

    pub(super) fn snapshot() -> Value {
        let issue = json!({
            "id": "I_issue",
            "number": 27,
            "url": "https://github.com/PerishLab/concord/issues/27",
            "title": "Bounded projection",
            "body": "## Problem\nLedger drift\n\n## Outcome\nProject GitHub\n\n## Acceptance\n- [x] bounded\n\n## Non-goals\nMutation\n",
            "state": "OPEN",
            "updatedAt": "2026-09-28T00:00:00Z",
            "issueType": {"name": "Feature"},
            "repository": {"nameWithOwner": "PerishLab/concord"},
            "parent": null,
            "subIssues": connection(Vec::<Value>::new()),
            "subIssuesSummary": {"total": 0, "completed": 0, "percentCompleted": 0},
            "blockedBy": connection(Vec::<Value>::new()),
            "blocking": connection(Vec::<Value>::new()),
            "timelineItems": connection(vec![pull()]),
            "comments": connection(vec![comment()]),
        });
        let repository =
            json!({"id": "R_concord", "nameWithOwner": "PerishLab/concord", "issue": issue});
        json!({"data": {"repository": repository}})
    }

    fn strict() -> Value {
        let empty = json!({"total": 0, "rows": [], "page": {"more": false, "cursor": null}});
        let issue = json!({
            "id": "I_issue",
            "number": 27,
            "title": "Bounded projection",
            "body": "## Problem\nLedger drift\n\n## Outcome\nProject GitHub\n\n## Acceptance\n- [x] bounded\n\n## Non-goals\nMutation\n",
            "url": "https://github.com/PerishLab/concord/issues/27",
            "state": "OPEN",
            "reason": null,
            "updated": "2026-09-28T00:00:00Z",
            "writable": true,
            "kind": {"name": "Feature"},
            "repository": {"id": "R_concord"},
            "labels": empty,
            "comments": empty,
            "children": empty,
            "blockers": empty,
        });
        let repository =
            json!({"id": "R_concord", "nameWithOwner": "PerishLab/concord", "issue": issue});
        json!({"data": {"repository": repository}})
    }

    fn pull() -> Value {
        let source = json!({
            "__typename": "PullRequest",
            "id": "PR_pull",
            "number": 32,
            "url": "https://github.com/PerishLab/plumb/pull/32",
            "title": "Deliver projection",
            "state": "MERGED",
            "mergedAt": "2026-09-28T00:00:00Z",
            "updatedAt": "2026-09-28T00:00:00Z",
            "repository": {"nameWithOwner": "PerishLab/plumb"}
        });
        json!({"source": source})
    }

    fn comment() -> Value {
        json!({
            "body": "Released https://releases.plumb.perish.uk/v1/releases/stable/v1/distribution.json and https://releases.example.com/v1/releases/stable/v1/distribution.json",
            "url": "https://github.com/PerishLab/concord/issues/27#issuecomment-1"
        })
    }

    pub(super) fn connection(nodes: Vec<Value>) -> Value {
        json!({
            "totalCount": nodes.len(),
            "pageInfo": {"hasNextPage": false, "endCursor": "exact-end"},
            "nodes": nodes,
        })
    }

    pub(super) fn success(space: &Path, arguments: &[&str]) -> Value {
        let output = raw(space, None, arguments);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("Concord JSON")
    }

    pub(super) fn attached(space: &Path, server: &Server, arguments: &[&str]) -> Value {
        let output = raw(space, Some(server), arguments);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("Concord JSON")
    }

    pub(super) fn raw(space: &Path, server: Option<&Server>, arguments: &[&str]) -> Output {
        let mut command = spawn::concord(space);
        command
            .args(["--home", space.to_str().expect("root path"), "--json"])
            .args(arguments);
        if let Some(server) = server {
            server.attach(&mut command);
        }
        command.output().expect("run Concord")
    }
}
