use super::super::world::{decoded, refused};
use super::settle::{Fixture, judgment};
use super::wire::State;
use serde_json::{Value, json};

#[test]
fn refusals() {
    let scratch = tempfile::tempdir().unwrap();
    let missing = crate::spawn::concord(scratch.path())
        .args(["issue", "settle", "PerishLab/concord#83"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));

    let fixture = Fixture::open(State::source(true, false));
    let mut empty = judgment();
    empty["prose"] = "   ".into();
    refused(&fixture.settle(&empty, &[]), "concord.acceptance.prose");

    let mut unmet = judgment();
    unmet["judgment"] = "unmet".into();
    unmet["remaining"] = json!(["pending review"]);
    refused(&fixture.settle(&unmet, &[]), "concord.settle.judgment");

    let mut bare = judgment();
    bare["evidence"] = json!([]);
    refused(&fixture.settle(&bare, &[]), "concord.acceptance.protocol");

    let release = Fixture::open(State::release(true));
    refused(
        &release.settle(&judgment(), &[]),
        "concord.acceptance.protocol",
    );

    let mut auto = State::source(true, false);
    auto.kind = "Auto".into();
    let fixture = Fixture::open(auto);
    refused(
        &fixture.settle(&judgment(), &[]),
        "concord.issue.close.type",
    );

    let mut needs = State::source(true, false);
    needs.labels.push("needs:revalidation".into());
    let fixture = Fixture::open(needs);
    refused(
        &fixture.settle(&judgment(), &[]),
        "concord.issue.close.needs",
    );

    let mut legacy = State::source(true, false);
    legacy.labels.clear();
    legacy.comments.clear();
    let fixture = Fixture::open(legacy);
    refused(
        &fixture.settle(&judgment(), &[]),
        "concord.settle.declaration",
    );

    let mut blocked = State::source(true, false);
    blocked.mode = "blocker".into();
    let fixture = Fixture::open(blocked);
    refused(
        &fixture.settle(&judgment(), &[]),
        "concord.settle.conditions",
    );
}

#[test]
fn drift() {
    let mut before = State::source(false, false);
    before.mode = "drift-before-amend".into();
    let fixture = Fixture::open(before);
    let output = fixture.settle(&judgment(), &["--check-checklist", "--apply"]);
    refused(&output, "concord.settle.drift");
    let state = fixture.summary();
    assert_eq!(state["amends"], 0);
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 0);

    let mut blocked = State::source(false, false);
    blocked.mode = "blocker-after-amend".into();
    let fixture = Fixture::open(blocked);
    let output = fixture.settle(&judgment(), &["--check-checklist", "--apply"]);
    refused(&output, "concord.settle.conditions");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("concord acceptance show PerishLab/concord#83")
    );
    assert_eq!(error["error"]["details"]["attempted"], false);
    assert_eq!(
        error["error"]["details"]["recovery"],
        "concord acceptance show PerishLab/concord#83"
    );
    let state = fixture.summary();
    assert_eq!(state["amends"], 1);
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 0);

    let mut before = State::source(true, false);
    before.mode = "needs-before-comment".into();
    let fixture = Fixture::open(before);
    let output = fixture.settle(&judgment(), &["--apply"]);
    refused(&output, "concord.issue.close.needs");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("concord acceptance show PerishLab/concord#83")
    );
    assert_eq!(error["error"]["details"]["attempted"], false);
    assert_eq!(
        error["error"]["details"]["recovery"],
        "concord acceptance show PerishLab/concord#83"
    );
    assert_eq!(
        error["error"]["details"]["plan"]["plan"]["schema"],
        "concord.acceptance-plan/v1"
    );
    let state = fixture.summary();
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 0);

    let mut between = State::source(true, false);
    between.mode = "drift-after-comment".into();
    let fixture = Fixture::open(between);
    let output = fixture.settle(&judgment(), &["--apply"]);
    refused(&output, "concord.issue.close.needs");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("concord acceptance show PerishLab/concord#83")
    );
    assert_eq!(error["error"]["details"]["attempted"], false);
    assert_eq!(
        error["error"]["details"]["recovery"],
        "concord acceptance show PerishLab/concord#83"
    );
    assert_eq!(
        error["error"]["details"]["plan"]["plan"]["schema"],
        "concord.acceptance-plan/v1"
    );
    let state = fixture.summary();
    assert_eq!(state["posts"], 1);
    assert_eq!(state["closes"], 0);
}

#[test]
fn authority() {
    let mut input = judgment();
    input["release"] = json!({
        "marker": "v1.0.0",
        "distribution": "https://releases.example.org/v1/releases/stable/v1.0.0/distribution.json",
        "inclusion": ["manual inclusion check"],
    });
    for (checked, extra) in [
        (true, &["--apply"][..]),
        (false, &["--check-checklist", "--apply"][..]),
        (true, &[][..]),
    ] {
        let fixture = Fixture::open(State::release(checked));
        let output = fixture.settle(&input, extra);
        refused(&output, "concord.settle.release");
        let state = fixture.summary();
        assert!(state["manifests"].as_u64().unwrap() >= 1);
        assert_eq!(state["amends"], 0);
        assert_eq!(state["posts"], 0);
        assert_eq!(state["closes"], 0);
    }
}

#[test]
fn unknown() {
    let mut amend = State::source(false, false);
    amend.mode = "amend-unknown".into();
    let fixture = Fixture::open(amend);
    let output = fixture.settle(&judgment(), &["--check-checklist", "--apply"]);
    refused(&output, "concord.settle.indeterminate");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("concord acceptance show")
    );
    let state = fixture.summary();
    assert_eq!(state["amends"], 1);
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 0);

    let mut comment = State::source(true, false);
    comment.mode = "comment-unknown".into();
    let fixture = Fixture::open(comment);
    let plans = fixture.root.path().join("plans");
    let output = fixture.settle(
        &judgment(),
        &["--apply", "--plan-dir", plans.to_str().unwrap()],
    );
    refused(&output, "concord.settle.indeterminate");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("concord acceptance show")
    );
    assert!(plans.join("acceptance-plan.json").is_file());
    let state = fixture.summary();
    assert_eq!(state["posts"], 1);
    assert_eq!(state["closes"], 0);

    let mut close = State::source(true, false);
    close.mode = "close-unknown".into();
    let fixture = Fixture::open(close);
    let plans = fixture.root.path().join("plans");
    let output = fixture.settle(
        &judgment(),
        &["--apply", "--plan-dir", plans.to_str().unwrap()],
    );
    refused(&output, "concord.issue.close.indeterminate");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("concord issue close recover")
    );
    let saved = plans.join("close-plan.json");
    assert!(saved.is_file());
    let state = fixture.summary();
    assert_eq!(state["posts"], 1);
    assert_eq!(state["closes"], 1);

    fixture.state.lock().unwrap().mode = "ok".into();
    let recovered = decoded(&fixture.recover(&saved));
    assert_eq!(recovered["closure"]["outcome"], "observed-closed");
    assert_eq!(recovered["closure"]["attempted"], false);
    assert_eq!(fixture.summary()["closes"], 1);
}
