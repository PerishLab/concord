use super::super::spawn::{Reply, Server};
use super::unix::{PLUMB, attached, connection, handle, raw, snapshot, success};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const ISSUE: &str = "PerishLab/concord#27";
const HANDOFF: &[&str] = &["issue", "preflight", "handoff", ISSUE];

fn replay(rows: Vec<Value>) -> Value {
    let mut data = snapshot();
    data["data"]["repository"]["issue"]["comments"] = connection(rows);
    data
}

fn comment(id: u64, body: &str) -> Value {
    json!({"body":body,"url":format!("https://github.com/PerishLab/concord/issues/27#issuecomment-{id}")})
}

#[test]
fn summary() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path();
    success(root, &["issue", "bootstrap"]);
    let server =
        Server::start(|_| Reply::json(replay(vec![comment(9, "old"), comment(10, "new")])));
    let report = &attached(root, &server, HANDOFF)["handoff"];
    assert_eq!(report["comments"]["latest"]["body"]["text"], "new");
    assert_eq!(report["local"]["members"], 0);
    assert_eq!(report["local"]["authority"], "unknown");
    assert_eq!(
        report["source_merges"][0],
        "https://github.com/PerishLab/plumb/pull/32"
    );
    assert_eq!(report["formal_release"], "unchecked");
    assert_eq!(report["consumer_verification"], "unchecked");
    assert_eq!(report["native_state"], "open");
    assert!(report.get("ready").is_none());
}

#[test]
fn refused() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path();
    success(root, &["issue", "bootstrap"]);
    for data in [
        json!({"data":null}),
        replay(vec![comment(1, "a"), comment(1, "b")]),
    ] {
        let server = Server::start(move |_| Reply::json(data.clone()));
        let output = raw(root, Some(&server), HANDOFF);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

fn timeline() -> Reply {
    let mut row = snapshot()["data"]["repository"]["issue"]["comments"]["nodes"][0].clone();
    row["id"] = json!("IC_one");
    row["created"] = json!("2026-09-28T00:00:00Z");
    row["updated"] = row["created"].clone();
    let list = json!({"total":1,"rows":[row],"page":{"more":false,"cursor":null}});
    let issue = json!({"id":"I_issue","number":27,"list":list});
    let repository = json!({"nameWithOwner":"PerishLab/concord","issue":issue});
    Reply::json(json!({"data":{"repository":repository}}))
}

#[test]
#[ignore = "measure loopback CLI calls separately after summary passes"]
fn benchmark() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path();
    success(root, &["issue", "bootstrap"]);
    let meter = Arc::new(Mutex::new((0, 0)));
    let counts = meter.clone();
    let server = Server::start(move |request| {
        let bytes = request.body.len();
        let reply = if request.query().contains("RunsealTimeline") {
            timeline()
        } else {
            handle(request, Some(PLUMB))
        };
        let mut stats = counts.lock().expect("meter");
        stats.0 += 1;
        stats.1 += bytes + reply.body.len();
        reply
    });
    let direct = [
        &["issue", "preflight", "existing", ISSUE][..],
        &["issue", "ready", ISSUE],
        &["issue", "comments", ISSUE, "--tail", "1"],
    ];
    for commands in [&[HANDOFF][..], &direct] {
        let started = Instant::now();
        let mut bytes = 0;
        for args in commands {
            let report = attached(root, &server, args);
            bytes += serde_json::to_vec(&report).expect("json").len();
            assert!(
                report.to_string().contains("distribution.json")
                    || report["preflight"]["complete"] == true
            );
        }
        let stats = std::mem::take(&mut *meter.lock().expect("meter"));
        eprintln!(
            "commands={} calls={} HTTP body bytes={} JSON bytes={bytes} elapsed={:?}",
            commands.len(),
            stats.0,
            stats.1,
            started.elapsed()
        );
    }
}

#[test]
fn keel229() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path();
    success(root, &["issue", "bootstrap"]);
    let old = json!({"url":"https://github.com/PerishLab/keel/issues/229#issuecomment-7644501136","body":"PerishLab/plumb#873 正修复此路径，保留原提交、版本和验收要求。"});
    let new = json!({"url":"https://github.com/PerishLab/keel/issues/229#issuecomment-7645798558","body":"PerishLab/plumb#873 已合入，原始发布线打标成功。"});
    for rows in [vec![old.clone()], vec![old.clone(), new]] {
        let expected = rows.last().expect("latest").clone();
        let server = Server::start(move |_| Reply::json(replay(rows.clone())));
        let report = &attached(root, &server, HANDOFF)["handoff"];
        assert_eq!(
            report["comments"]["latest"]["body"]["text"],
            expected["body"]
        );
        assert_eq!(report["comments"]["history"][0]["url"], old["url"]);
        assert_eq!(report["blocked_by"], json!([]));
        assert_eq!(report["formal_release"], "unchecked");
    }
}

#[test]
fn enigma13() {
    use concord_core::acceptance::{Marker, Reference, Target};
    let declaration = Marker::Declaration {
        target: Target::Release,
        promise: "original".into(),
    };
    let amendment = Marker::Amendment {
        target: Target::Release,
        promise: "适用漏测必须补齐".into(),
        predecessor: Reference {
            node: "IC_original".into(),
            digest: "0".repeat(64),
        },
        reason: "scope".into(),
    };
    let limit = "Enigma 仅接收整字节，故只计入排除数。";
    let body = format!(
        "{}{}\n\n{}",
        "向量".repeat(250),
        limit,
        amendment.render().expect("amendment")
    );
    let rows = vec![
        comment(1, &declaration.render().expect("declaration")),
        json!({"body":body,"url":"https://github.com/PerishLab/enigma/issues/13#issuecomment-7643305582"}),
    ];
    let fixture = tempfile::tempdir().expect("fixture");
    success(fixture.path(), &["issue", "bootstrap"]);
    let server = Server::start(move |_| Reply::json(replay(rows.clone())));
    let report = &attached(fixture.path(), &server, HANDOFF)["handoff"]["comments"];
    assert_eq!(report["history"][0]["purpose"], "declaration");
    assert_eq!(report["history"][1]["purpose"], "amendment");
    assert_eq!(report["last_reported_target"], "release");
    assert!(
        report["latest"]["body"]["text"]
            .as_str()
            .expect("text")
            .contains(limit)
    );
}

#[test]
fn hanlin185() {
    let fixture = tempfile::tempdir().expect("fixture");
    success(fixture.path(), &["issue", "bootstrap"]);
    let server = Server::start(|_| {
        let mut data = replay(vec![comment(1, &"交接".repeat(3000))]);
        data["data"]["repository"]["issue"]["body"] =
            json!("## Outcome\nDepth 2\n## Acceptance\n- [ ] 交接复核");
        Reply::json(data)
    });
    let report = &attached(fixture.path(), &server, HANDOFF)["handoff"];
    assert!(
        report["sections"]
            .as_str()
            .expect("diagnostic")
            .contains("## problem")
    );
    assert_eq!(report["comments"]["latest"]["body"]["truncated"], true);
    assert_eq!(report["checklist"]["open"], 1);
}

#[test]
fn pages() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path();
    success(root, &["issue", "bootstrap"]);
    for drift in [false, true] {
        let server = Server::start(move |request| {
            let second = request.variables()["commentsAfter"] == "more";
            let mut data = replay(vec![if second {
                comment(10, "new")
            } else {
                comment(9, "old")
            }]);
            let issue = &mut data["data"]["repository"]["issue"];
            issue["comments"]["totalCount"] = json!(2);
            if !second {
                issue["comments"]["pageInfo"]["hasNextPage"] = true.into();
                issue["comments"]["pageInfo"]["endCursor"] = "more".into();
            } else if drift {
                issue["updatedAt"] = json!("2026-09-30T00:00:00Z");
            }
            Reply::json(data)
        });
        if drift {
            assert!(!raw(root, Some(&server), HANDOFF).status.success());
        } else {
            let report = &attached(root, &server, HANDOFF)["handoff"];
            assert_eq!(report["pages"], 2);
            assert_eq!(report["comments"]["latest"]["body"]["text"], "new");
            let args = [HANDOFF, &["--max-pages", "1"]].concat();
            assert!(!raw(root, Some(&server), &args).status.success());
        }
    }
}
