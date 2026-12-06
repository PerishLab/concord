use super::super::execution::unix::{Facts, ticket};
use super::super::spawn::{Reply, Request, Server};
use super::unix::{code, json, run};
use serde_json::{Value, json as value};

#[test]
fn inline() {
    let fixture = tempfile::tempdir().expect("fixture");
    let home = fixture.path().join("vacant");
    let server = Server::start(|request: Request| {
        if request.query().contains("RunsealIssue") {
            let facts = Facts {
                node: "I_issue",
                stable: "R_concord",
                coordinate: "PerishLab/concord",
                number: 83,
            };
            return Reply::json(ticket(&facts, "OPEN", "Feature", "2026-12-06T00:00:00Z"));
        }
        let body = request.variables()["body"].clone();
        let node = value!({
            "id": "IC_inline",
            "url": "https://github.com/PerishLab/concord/issues/83#issuecomment-1",
            "body": body,
            "created": "2026-12-06T00:00:01Z",
            "updated": "2026-12-06T00:00:01Z",
        });
        let addition = value!({"subject": {"id": "I_issue"}, "commentEdge": {"node": node}});
        Reply::json(value!({"data": {"addComment": addition}}))
    });

    let posted = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "comment",
            "PerishLab/concord#83",
            "--body",
            "Ready for review.",
        ],
    ));
    assert_eq!(posted["comment"]["execution"]["agent"], "agy");
    assert_eq!(posted["comment"]["node"], "IC_inline");

    let file = fixture.path().join("note.md");
    std::fs::write(&file, "From file.\n").expect("write note");
    let conflict = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "comment",
            "PerishLab/concord#83",
            "--body",
            "Inline.",
            "--input",
            file.to_str().expect("file"),
        ],
    );
    assert_eq!(conflict.status.code(), Some(2));

    let bare = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "comment",
            "PerishLab/concord#83",
            "--body",
            "{\"raw\":true}",
        ],
    );
    assert_eq!(code(bare), "concord.issue.comment.json");
}

#[test]
fn history() {
    let fixture = tempfile::tempdir().expect("fixture");
    let home = fixture.path().join("vacant");
    let signed = signed("L1 finished benchmark.", "agy", "agy-squad-session");
    let legacy = "Legacy note.\n\n<!-- concord.issue-comment/v1\n{\"agent\":\"codex\",\"session\":\"codex-1\",\"host\":\"lab/linux\"}\n-->";
    let rows = [
        entry("IC_one", "Plain human note.", 1),
        entry("IC_two", legacy, 2),
        entry("IC_three", &signed, 3),
    ];
    let server = Server::start(move |request: Request| {
        let vars = request.variables();
        match vars["after"].as_str() {
            Some("cur-0") => timeline(&rows[..2], Some("cur-2"), 3),
            None => timeline(&rows[..2], Some("cur-1"), 3),
            Some("cur-1") => timeline(&rows[2..], None, 3),
            _ => Reply::status(500, value!({"message": "unexpected cursor"})),
        }
    });

    let paged = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "comments",
            "PerishLab/concord#83",
            "--page-size",
            "2",
            "--after",
            "cur-0",
        ],
    ));
    assert_eq!(paged["comments"]["schema"], "concord.issue-comments/v1");
    assert_eq!(paged["comments"]["mode"], "page");
    assert_eq!(paged["comments"]["requested_after"], "cur-0");
    assert_eq!(paged["comments"]["has_next_page"], true);
    assert_eq!(paged["comments"]["end_cursor"], "cur-2");
    assert_eq!(paged["comments"]["nodes"][0]["signature"], Value::Null);
    assert_eq!(paged["comments"]["nodes"][1]["signature"]["format"], "v1");
    assert_eq!(paged["comments"]["nodes"][1]["signature"]["agent"], "codex");

    let tailed = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &["issue", "comments", "PerishLab/concord#83", "--tail", "2"],
    ));
    assert_eq!(tailed["comments"]["mode"], "tail");
    assert_eq!(tailed["comments"]["total"], 3);
    assert_eq!(tailed["comments"]["has_next_page"], false);
    let nodes = tailed["comments"]["nodes"].as_array().expect("nodes");
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0]["node"], "IC_two");
    assert_eq!(nodes[1]["node"], "IC_three");
    assert_eq!(nodes[1]["signature"]["format"], "v2");
    assert_eq!(nodes[1]["signature"]["agent"], "agy");

    let conflict = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "comments",
            "PerishLab/concord#83",
            "--tail",
            "2",
            "--after",
            "cur-1",
        ],
    );
    assert_eq!(conflict.status.code(), Some(2));

    let overflow = Server::start(|request: Request| {
        let step = request.variables()["after"]
            .as_str()
            .and_then(|cursor| cursor.strip_prefix("p-"))
            .and_then(|num| num.parse::<usize>().ok())
            .unwrap_or(0);
        let id = format!("IC_{step}");
        let row = entry(&id, "Note", step + 1);
        let next = format!("p-{}", step + 1);
        timeline(&[row], Some(&next), 25)
    });
    let truncated = run(
        fixture.path(),
        &home,
        Some(&overflow),
        &["issue", "comments", "PerishLab/concord#83", "--tail", "5"],
    );
    assert_eq!(code(truncated), "concord.issue.comments.truncated");
}

fn signed(prose: &str, agent: &str, session: &str) -> String {
    let version = plumb::version!("CONCORD");
    let redacted = format!("{}…{}", &session[..4], &session[session.len() - 4..]);
    let marker = value!({
        "concord_version": version,
        "agent": agent,
        "session": redacted,
        "summary": format!("Concord {version} · Agy · {redacted}"),
    });
    format!("{prose}\n\n<!-- concord.issue-comment/v2\n{marker}\n-->")
}

fn entry(id: &str, body: &str, index: usize) -> Value {
    value!({
        "id": id,
        "url": format!("https://github.com/PerishLab/concord/issues/83#issuecomment-{index}"),
        "body": body,
        "created": "2026-12-06T00:00:00Z",
        "updated": "2026-12-06T00:00:00Z",
    })
}

fn timeline(rows: &[Value], cursor: Option<&str>, total: usize) -> Reply {
    let page = value!({"more": cursor.is_some(), "cursor": cursor});
    let list = value!({"total": total, "rows": rows, "page": page});
    let issue = value!({"id": "I_issue", "number": 83, "list": list});
    let repo = value!({"nameWithOwner": "PerishLab/concord", "issue": issue});
    Reply::json(value!({"data": {"repository": repo}}))
}
