use super::super::spawn::{Reply, Request, Server};
use super::unix::{code, json, run};
use serde_json::{Value, json as value};
use std::sync::{Arc, Mutex};

#[test]
fn search() {
    let fixture = tempfile::tempdir().expect("fixture");
    let home = fixture.path().join("vacant");
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let recorded = Arc::clone(&seen);
    let server = Server::start(move |request: Request| {
        let query = request.variables()["query"]
            .as_str()
            .expect("query")
            .to_string();
        let more = query.contains("squad:paged");
        recorded.lock().expect("queries").push(query);
        let first = entry("I_two", "PerishLab/simplex", 12, "OPEN");
        let second = entry("I_one", "PerishLab/concord", 9, "OPEN");
        let page = value!({"more": more, "cursor": more.then_some("cur-next")});
        let payload = value!({"total": 2, "page": page, "rows": [first, second]});
        Reply::json(value!({"data": {"search": payload}}))
    });

    let repo = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "find",
            "--repo",
            "PerishLab/concord",
            "--label",
            "squad:ready",
            "--label",
            "priority:high",
        ],
    ));
    assert_eq!(repo["find"]["schema"], "concord.issue-find/v1");
    assert_eq!(repo["find"]["complete"], true);
    assert_eq!(
        repo["find"]["query"],
        "repo:PerishLab/concord is:issue is:open label:\"priority:high\" label:\"squad:ready\""
    );
    assert_eq!(repo["find"]["nodes"][0]["repository"], "PerishLab/concord");
    assert_eq!(repo["find"]["nodes"][1]["repository"], "PerishLab/simplex");

    let owner = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "find",
            "--owner",
            "PerishLab",
            "--state",
            "closed",
            "--label",
            "squad:paged",
            "--max-pages",
            "1",
        ],
    ));
    assert_eq!(
        owner["find"]["query"],
        "user:PerishLab is:issue is:closed label:\"squad:paged\""
    );
    assert_eq!(owner["find"]["complete"], false);
    assert_eq!(owner["find"]["diagnostics"][0]["code"], "truncated");
    assert_eq!(seen.lock().expect("queries").len(), 2);

    let unscoped = run(fixture.path(), &home, Some(&server), &["issue", "find"]);
    assert_eq!(code(unscoped), "concord.issue.find.scope");

    let both = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "find",
            "--owner",
            "PerishLab",
            "--repo",
            "PerishLab/concord",
        ],
    );
    assert_eq!(both.status.code(), Some(2));

    for args in [
        vec!["issue", "find", "--owner", "bad_owner"],
        vec!["issue", "find", "--repo", "invalid"],
        vec![
            "issue",
            "find",
            "--repo",
            "PerishLab/concord",
            "--label",
            "bad\"quote",
        ],
    ] {
        let refused = run(fixture.path(), &home, Some(&server), &args);
        assert_eq!(code(refused), "concord.issue.find.input");
    }
}

fn entry(id: &str, repository: &str, number: i64, state: &str) -> Value {
    value!({
        "__typename": "Issue",
        "id": id,
        "number": number,
        "url": format!("https://github.com/{repository}/issues/{number}"),
        "title": format!("Issue {number}"),
        "body": "Body",
        "state": state,
        "updated": "2026-12-06T00:00:00Z",
        "kind": {"name": "Task"},
        "repository": {"name": repository},
    })
}
