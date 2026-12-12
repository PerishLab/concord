use super::super::{settled::open, ship::invoke, unix::refused};
use super::{Probe, refuses};
use serde_json::{Value, json};

struct Case {
    field: &'static str,
    changed: Value,
    code: &'static str,
    expected: &'static str,
}

#[test]
fn fields() {
    let fixture = tempfile::tempdir().expect("fixture");
    let seat = Probe::open(fixture.path());
    let original = seat.plan();
    let plan: Value = serde_json::from_slice(&original).expect("envelope");

    for case in [
        Case {
            field: "revision",
            changed: json!(100),
            code: "concord.issue.stale",
            expected: "issue.revision",
        },
        Case {
            field: "boundary/key",
            changed: json!(100),
            code: "concord.delivery.stale",
            expected: "boundary.proof",
        },
    ] {
        let mut envelope = plan.clone();
        let pointer = format!("/plan/{}", case.field);
        *envelope.pointer_mut(&pointer).expect("plan field") = case.changed;
        let bytes = serde_json::to_vec(&envelope).expect("envelope");
        let refused = seat.poll(&bytes, true);
        refuses(&refused, case.code);
        let details = diagnostic(&refused);
        assert_eq!(details["changed"], json!([case.expected]), "{details}");
        assert_eq!(details["unobserved"], json!([]));
    }

    std::fs::write(seat.space.join("issue-title"), "Private changed title").expect("title");
    let refused = seat.poll(&original, true);
    refuses(&refused, "concord.delivery.stale");
    assert_eq!(
        diagnostic(&refused)["changed"],
        json!(["issue.narrative.title"])
    );

    std::fs::write(
        seat.space.join("issue-body"),
        "## Outcome\nPrivate changed body",
    )
    .expect("body");
    let refused = seat.poll(&original, true);
    refuses(&refused, "concord.delivery.stale");
    assert_eq!(
        diagnostic(&refused)["changed"],
        json!(["issue.narrative.title", "issue.narrative.outcome"])
    );
    for machine in [false, true] {
        let error = seat.poll(&original, machine);
        let message = String::from_utf8_lossy(&error.stderr);
        assert!(message.contains("issue.narrative.outcome"), "{message}");
        assert!(
            message.contains("concord issue delivery prepare"),
            "{message}"
        );
        assert!(!message.contains("Private changed"), "{message}");
        assert!(!message.contains("Pipe exact plan"), "{message}");
    }

    std::fs::write(seat.space.join("provider-failure"), "once").expect("unknown Issue");
    let refused = seat.poll(&original, true);
    refuses(&refused, "concord.issue.projection.provider");
    let details = diagnostic(&refused);
    assert_eq!(details["changed"], json!([]));
    assert_eq!(
        details["unobserved"],
        json!(["issue.snapshot", "issue.acceptance"])
    );
    assert!(!seat.space.join("pull-state").exists());
    for name in ["issue-title", "issue-body", "provider-failure"] {
        std::fs::remove_file(seat.space.join(name)).expect("restore");
    }
    let landed = seat.poll(&original, true);
    assert!(
        landed.status.success(),
        "{}",
        String::from_utf8_lossy(&landed.stderr)
    );
}

#[test]
fn concurrent() {
    let fixture = tempfile::tempdir().expect("fixture");
    let seat = Probe::open(fixture.path());
    let plan = seat.plan();
    std::fs::write(seat.space.join("mutate-issue-after"), "1").expect("update between rechecks");
    let output = seat.poll(&plan, true);
    refuses(&output, "concord.delivery.stale");
    assert_eq!(
        diagnostic(&output)["changed"],
        json!(["issue.narrative.title"])
    );
    assert!(!seat.space.join("pull-state").exists());
    assert!(!seat.space.join("gate-marks").exists());
    assert!(!seat.space.join("merge-attempts").exists());
}

pub(super) fn diagnostic(output: &std::process::Output) -> Value {
    let error: Value = serde_json::from_slice(&output.stderr).expect("refusal");
    error["error"]["details"].clone()
}

#[test]
fn unknown() {
    let fixture = tempfile::tempdir().expect("fixture");
    let space = fixture.path();
    let server = open(space);
    std::fs::write(space.join("plans"), "obstruct retention").expect("fixture");
    std::fs::write(space.join("fail-create"), "one").expect("unknown provider write");
    let output = invoke(space, Some(&server), &[]);
    refused(&output, "concord.delivery.provider");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("plan could not be retained"), "{stderr}");
    assert!(
        stderr.contains("reconcile any prior provider action"),
        "{stderr}"
    );
    assert!(!stderr.contains("Pipe exact plan"), "{stderr}");
    assert!(!stderr.contains("concord issue delivery land"), "{stderr}");
    let error: Value = serde_json::from_str(&stderr).expect("refusal");
    let details = &error["error"]["details"];
    assert_eq!(details["recovery"]["state"], "inspect");
    assert!(details["plan"].is_null());
    assert!(details.get("resume").is_none());
    assert!(details.get("envelope").is_none());
    assert!(!space.join("pull-state").exists());
}

#[test]
fn stale() {
    for obstructed in [false, true] {
        let fixture = tempfile::tempdir().expect("fixture");
        let space = fixture.path();
        let server = open(space);
        if obstructed {
            std::fs::write(space.join("plans"), "obstruct retention").expect("fixture");
        }
        std::fs::write(space.join("mutate-issue-after"), "1").expect("change after prepare");
        let output = invoke(space, Some(&server), &[]);
        refused(&output, "concord.delivery.stale");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stderr.contains("Private changed title"), "{stderr}");
        assert!(!stderr.contains("Pipe exact plan"), "{stderr}");
        assert!(!stderr.contains("concord issue delivery land"), "{stderr}");
        assert!(
            stderr.contains("concord issue delivery prepare"),
            "{stderr}"
        );
        let error: Value = serde_json::from_str(&stderr).expect("refusal");
        let details = &error["error"]["details"];
        assert_eq!(details["plan"].is_null(), obstructed, "{details}");
        assert_eq!(details["recovery"]["state"], "changed");
        assert_eq!(
            details["cause"]["changed"],
            serde_json::json!(["issue.narrative.title"])
        );
        assert!(details.get("envelope").is_none());
        assert!(details.get("resume").is_none());
        assert!(!space.join("pull-state").exists());
    }
}
