#[cfg(unix)]
mod comments;
#[cfg(windows)]
mod cwd;
#[cfg(unix)]
mod find;
#[cfg(unix)]
mod labels;

#[cfg(unix)]
mod unix {
    use super::super::execution::unix::{Facts, ticket};
    use super::super::projection::unix::{PLUMB, serve};
    use super::super::spawn::{self, Reply, Request, Server};
    use serde_json::{Value, json};
    use std::path::Path;
    use std::process::Output;

    #[test]
    fn spaceless() {
        let fixture = tempfile::tempdir().expect("fixture");
        let untouched = fixture.path().join("untouched");
        let projection = serve(Some(PLUMB));
        let brief = run(
            fixture.path(),
            &untouched,
            Some(&projection),
            &["issue", "brief", "PerishLab/concord#27"],
        );
        assert!(
            brief.status.success(),
            "{}",
            String::from_utf8_lossy(&brief.stderr)
        );
        assert!(!untouched.exists());

        configure(fixture.path());
        let vacant = fixture.path().join("vacant");
        for args in [
            &["issue", "brief", "PerishLab/concord#27"][..],
            &["issue", "graph", "PerishLab/concord#27", "--max-nodes", "4"][..],
            &["issue", "ready", "PerishLab/concord#27"][..],
        ] {
            let value = json(run(fixture.path(), &vacant, Some(&projection), args));
            assert!(value.is_object());
        }

        let coordinator = Server::start(handle);
        for args in [
            &[
                "issue",
                "comment",
                "PerishLab/concord#83",
                "--body",
                "Squad check-in.",
            ][..],
            &["issue", "comments", "PerishLab/concord#83", "--tail", "1"][..],
            &["issue", "label", "PerishLab/concord#83"][..],
            &[
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "squad:ready",
            ][..],
            &[
                "issue",
                "find",
                "--repo",
                "PerishLab/concord",
                "--label",
                "squad:ready",
            ][..],
        ] {
            let value = json(run(fixture.path(), &vacant, Some(&coordinator), args));
            assert!(value.is_object());
        }

        verify(&vacant);
    }

    fn configure(scratch: &Path) {
        let config = scratch.join("home").join(".concord");
        std::fs::create_dir_all(&config).expect("config home");
        let closed = std::net::TcpListener::bind("127.0.0.1:0").expect("listen");
        let endpoint = format!("http://{}", closed.local_addr().expect("address"));
        drop(closed);
        std::fs::write(
            config.join("concord.toml"),
            format!("[locus]\nenabled = true\nendpoint = \"{endpoint}\"\n"),
        )
        .expect("config");
    }

    fn verify(vacant: &Path) {
        assert!(!vacant.join("state/space.json").exists());
        assert!(!vacant.join("state/estate.sqlite3").exists());
        assert!(!vacant.join("workspace").exists());
        let buffer = vacant.join("state/locus/active.jsonl");
        let atoms = std::fs::read_to_string(buffer)
            .expect("Locus buffer")
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("Locus atom"))
            .collect::<Vec<_>>();
        let commands = atoms
            .iter()
            .filter(|atom| atom["payload"]["event"] == "provider.call")
            .filter_map(|atom| atom["context"]["concord.command"].as_str())
            .collect::<Vec<_>>();
        for expected in [
            "issue.brief",
            "issue.graph",
            "issue.ready",
            "issue.comment",
            "issue.comments",
            "issue.label",
            "issue.find",
        ] {
            assert!(commands.contains(&expected), "missing {expected}");
        }
    }

    fn handle(request: Request) -> Reply {
        let query = request.query();
        if query.contains("RunsealIssue") {
            let facts = Facts {
                node: "I_issue",
                stable: "R_concord",
                coordinate: "PerishLab/concord",
                number: 83,
            };
            return Reply::json(ticket(&facts, "OPEN", "Feature", "2026-12-06T00:00:00Z"));
        }
        if query.contains("addComment") {
            return commented(&request.variables()["body"]);
        }
        if query.contains("list:comments") {
            let row = json!({
                "id": "IC_one",
                "url": "https://github.com/PerishLab/concord/issues/83#issuecomment-1",
                "body": "Squad check-in.",
                "created": "2026-12-06T00:00:01Z",
                "updated": "2026-12-06T00:00:01Z",
            });
            return timeline(vec![row], None, 1);
        }
        if query.contains("list:labels") {
            return timeline(vec![json!({"name": "squad:ready"})], None, 1);
        }
        if query.contains("RunsealBadge") {
            return badge();
        }
        if query.contains("RunsealAttachLabel") || query.contains("RunsealDetachLabel") {
            return altered();
        }
        if query.contains("RunsealSearch") {
            return found();
        }
        Reply::status(500, json!({"message": "unexpected"}))
    }

    fn commented(body: &Value) -> Reply {
        let node = json!({
            "id": "IC_one",
            "url": "https://github.com/PerishLab/concord/issues/83#issuecomment-1",
            "body": body,
            "created": "2026-12-06T00:00:01Z",
            "updated": "2026-12-06T00:00:01Z",
        });
        let edge = json!({"node": node});
        let addition = json!({"subject": {"id": "I_issue"}, "commentEdge": edge});
        Reply::json(json!({"data": {"addComment": addition}}))
    }

    fn badge() -> Reply {
        let label = json!({"id": "L_ready", "name": "squad:ready"});
        let repo = json!({"id": "R_concord", "label": label});
        Reply::json(json!({"data": {"repository": repo}}))
    }

    fn altered() -> Reply {
        let target = json!({"__typename": "Issue", "id": "I_issue"});
        let alter = json!({"labelable": target});
        Reply::json(json!({"data": {"alter": alter}}))
    }

    fn found() -> Reply {
        let row = json!({
            "__typename": "Issue",
            "id": "I_issue",
            "number": 83,
            "url": "https://github.com/PerishLab/concord/issues/83",
            "title": "Issue 83",
            "body": "Body",
            "state": "OPEN",
            "updated": "2026-12-06T00:00:00Z",
            "kind": {"name": "Feature"},
            "repository": {"name": "PerishLab/concord"},
        });
        let page = json!({"more": false, "cursor": null});
        let search = json!({"total": 1, "page": page, "rows": [row]});
        Reply::json(json!({"data": {"search": search}}))
    }

    fn timeline(rows: Vec<Value>, cursor: Option<&str>, total: usize) -> Reply {
        let page = json!({"more": cursor.is_some(), "cursor": cursor});
        let list = json!({"total": total, "rows": rows, "page": page});
        let issue = json!({"id": "I_issue", "number": 83, "list": list});
        let repo = json!({"nameWithOwner": "PerishLab/concord", "issue": issue});
        Reply::json(json!({"data": {"repository": repo}}))
    }

    pub(super) fn run(
        scratch: &Path,
        home: &Path,
        server: Option<&Server>,
        arguments: &[&str],
    ) -> Output {
        let mut command = spawn::concord(scratch);
        command
            .args(["--home", home.to_str().expect("home path"), "--json"])
            .args(arguments)
            .env("ANTIGRAVITY_CONVERSATION_ID", "agy-squad-session");
        if let Some(server) = server {
            server.attach(&mut command);
        }
        command.output().expect("run Concord")
    }

    pub(super) fn json(output: Output) -> Value {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("Concord JSON")
    }

    pub(super) fn code(output: Output) -> String {
        assert!(!output.status.success());
        let value: Value = serde_json::from_slice(&output.stderr).expect("JSON refusal");
        value["error"]["code"]
            .as_str()
            .expect("error code")
            .to_string()
    }
}
