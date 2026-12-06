use super::super::execution::unix::{Facts, ticket};
use super::super::spawn::{Reply, Request, Server};
use super::unix::{code, json, run};
use serde_json::{Value, json as value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

struct State {
    kind: String,
    catalog: BTreeMap<String, (String, String)>,
    attached: BTreeSet<String>,
    stale: bool,
}

#[test]
fn lifecycle() {
    let fixture = tempfile::tempdir().expect("fixture");
    let home = fixture.path().join("vacant");
    let mut catalog = BTreeMap::new();
    catalog.insert(
        "acceptance:release".into(),
        ("L_acc".into(), "acceptance:release".into()),
    );
    catalog.insert("bug".into(), ("L_bug".into(), "bug".into()));
    catalog.insert(
        "priority:high".into(),
        ("L_prio".into(), "priority:high".into()),
    );
    let attached = ["acceptance:release", "priority:high"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let state = Arc::new(Mutex::new(State {
        kind: "Feature".into(),
        catalog,
        attached,
        stale: false,
    }));
    let writes = Arc::new(AtomicUsize::new(0));
    let server = mock(&state, &writes);

    let inspected = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &["issue", "label", "PerishLab/concord#83"],
    ));
    assert_eq!(inspected["labels"]["schema"], "concord.issue-labels/v1");
    assert_eq!(inspected["labels"]["mutated"], false);
    assert_eq!(
        inspected["labels"]["names"],
        value!(["acceptance:release", "priority:high"])
    );
    assert_eq!(writes.load(Ordering::SeqCst), 0);

    let updated = json(run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "label",
            "PerishLab/concord#83",
            "--add",
            "squad:ready",
            "--add",
            "bug",
            "--remove",
            "priority:high",
        ],
    ));
    assert_eq!(updated["labels"]["mutated"], true);
    assert_eq!(updated["labels"]["minted"], value!(["squad:ready"]));
    assert_eq!(updated["labels"]["added"], value!(["bug", "squad:ready"]));
    assert_eq!(updated["labels"]["removed"], value!(["priority:high"]));
    assert_eq!(
        updated["labels"]["names"],
        value!(["acceptance:release", "bug", "squad:ready"])
    );
}

#[test]
fn refusals() {
    let fixture = tempfile::tempdir().expect("fixture");
    let home = fixture.path().join("vacant");
    let state = Arc::new(Mutex::new(State {
        kind: "Feature".into(),
        catalog: BTreeMap::new(),
        attached: BTreeSet::new(),
        stale: false,
    }));
    let writes = Arc::new(AtomicUsize::new(0));
    let server = mock(&state, &writes);

    for (args, expected) in [
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "acceptance:source",
            ],
            "concord.issue.label.reserved",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "Acceptance:release",
            ],
            "concord.issue.label.reserved",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--remove",
                "needs:revalidation",
            ],
            "concord.issue.label.reserved",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "squad:Bad_Name",
            ],
            "concord.issue.label.invalid",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "Squad:ready",
            ],
            "concord.issue.label.invalid",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "squad:bad--dash",
            ],
            "concord.issue.label.invalid",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "squad:ready",
                "--remove",
                "squad:ready",
            ],
            "concord.issue.label.conflict",
        ),
        (
            vec![
                "issue",
                "label",
                "PerishLab/concord#83",
                "--add",
                "squad:ready",
                "--add",
                "zebra-missing",
            ],
            "concord.issue.label.missing",
        ),
    ] {
        let output = run(fixture.path(), &home, Some(&server), &args);
        assert_eq!(code(output), expected);
        assert_eq!(writes.load(Ordering::SeqCst), 0);
    }

    state.lock().expect("state").kind = "Auto".into();
    let auto = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "label",
            "PerishLab/concord#83",
            "--add",
            "squad:ready",
        ],
    );
    assert_eq!(code(auto), "concord.issue.automation");
    assert_eq!(writes.load(Ordering::SeqCst), 0);

    state.lock().expect("state").kind.clear();
    let untyped = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "label",
            "PerishLab/concord#83",
            "--add",
            "squad:ready",
        ],
    );
    assert_eq!(code(untyped), "concord.issue.observe.type");

    state.lock().expect("state").kind = "Task".into();
    state.lock().expect("state").stale = true;
    let stale = run(
        fixture.path(),
        &home,
        Some(&server),
        &[
            "issue",
            "label",
            "PerishLab/concord#83",
            "--add",
            "squad:ready",
        ],
    );
    assert_eq!(code(stale), "concord.issue.label.disagreement");
}

fn mock(state: &Arc<Mutex<State>>, writes: &Arc<AtomicUsize>) -> Server {
    let state = Arc::clone(state);
    let writes = Arc::clone(writes);
    Server::start(move |request: Request| {
        let mut guard = state.lock().expect("state");
        dispatch(&request, &mut guard, &writes)
    })
}

fn dispatch(request: &Request, guard: &mut State, writes: &AtomicUsize) -> Reply {
    let query = request.query();
    let vars = request.variables();
    if query.contains("RunsealIssue") {
        let facts = Facts {
            node: "I_issue",
            stable: "R_concord",
            coordinate: "PerishLab/concord",
            number: 83,
        };
        return Reply::json(ticket(&facts, "OPEN", &guard.kind, "2026-12-06T00:00:00Z"));
    }
    if query.contains("list:labels") {
        return listed(&guard.attached);
    }
    if query.contains("RunsealBadge") {
        return lookup(&guard.catalog, &vars);
    }
    if query.contains("RunsealMint") {
        writes.fetch_add(1, Ordering::SeqCst);
        return minted(guard, &vars);
    }
    if query.contains("RunsealAttachLabel") || query.contains("RunsealDetachLabel") {
        writes.fetch_add(1, Ordering::SeqCst);
        return relabeled(guard, &vars, query.contains("RunsealAttachLabel"));
    }
    Reply::status(500, value!({"message": "unexpected"}))
}

fn listed(attached: &BTreeSet<String>) -> Reply {
    let rows: Vec<Value> = attached.iter().map(|name| value!({"name": name})).collect();
    let page = value!({"more": false, "cursor": null});
    let list = value!({"total": rows.len(), "rows": rows, "page": page});
    let issue = value!({"id": "I_issue", "number": 83, "list": list});
    let repo = value!({"nameWithOwner": "PerishLab/concord", "issue": issue});
    Reply::json(value!({"data": {"repository": repo}}))
}

fn lookup(catalog: &BTreeMap<String, (String, String)>, vars: &Value) -> Reply {
    let key = vars["label"].as_str().unwrap_or("").to_ascii_lowercase();
    let badge = catalog
        .get(&key)
        .map(|(id, name)| value!({"id": id, "name": name}));
    let repo = value!({"id": "R_concord", "label": badge});
    Reply::json(value!({"data": {"repository": repo}}))
}

fn minted(guard: &mut State, vars: &Value) -> Reply {
    assert_eq!(vars["color"], "1d76db");
    let name = vars["name"].as_str().expect("name").to_string();
    let id = format!("L_{}", guard.catalog.len() + 1);
    guard
        .catalog
        .insert(name.to_ascii_lowercase(), (id.clone(), name.clone()));
    let label = value!({"id": id, "name": name});
    let created = value!({"label": label});
    Reply::json(value!({"data": {"created": created}}))
}

fn relabeled(guard: &mut State, vars: &Value, attach: bool) -> Reply {
    let id = vars["labels"][0].as_str().unwrap_or("");
    let found = guard
        .catalog
        .values()
        .find(|(stored, _)| stored == id)
        .map(|(_, name)| name.clone())
        .expect("catalog label");
    if !guard.stale {
        if attach {
            guard.attached.insert(found);
        } else {
            guard.attached.remove(&found);
        }
    }
    let target = value!({"__typename": "Issue", "id": "I_issue"});
    let alter = value!({"labelable": target});
    Reply::json(value!({"data": {"alter": alter}}))
}
