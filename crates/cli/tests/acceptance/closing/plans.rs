use super::super::world::{decoded, refused};
use super::settle::{Fixture, judgment};
use super::wire::State;
use serde_json::Value;
use std::path::Path;
use std::process::Output;

fn diagnostic(output: &Output, path: &Path) {
    refused(output, "concord.settle.plan_dir");
    let json: Value = serde_json::from_slice(&output.stderr).unwrap();
    let error = json["error"]["message"].as_str().unwrap();
    assert!(error.contains("--plan-dir"), "{error}");
    assert!(error.contains(&path.display().to_string()), "{error}");
    assert!(!error.contains("concord.input.read"), "{error}");
}

fn unchanged(fixture: &Fixture) {
    let state = fixture.summary();
    assert_eq!(state["amends"], 0);
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 0);
}

#[test]
fn preview() {
    for relative in [false, true] {
        let fixture = Fixture::open(State::source(true, false));
        let plans = fixture.root.path().join("new-plans");
        let argument = if relative {
            plans
                .strip_prefix(fixture.root.path())
                .unwrap()
                .to_str()
                .unwrap()
        } else {
            plans.to_str().unwrap()
        };
        let report = decoded(&fixture.settle(&judgment(), &["--plan-dir", argument]));
        assert_eq!(report["schema"], "concord.issue-settle-preview/v1");
        assert!(!plans.exists());
        unchanged(&fixture);
    }
}

#[test]
fn nested() {
    let fixture = Fixture::open(State::source(true, false));
    let plans = fixture.root.path().join("new").join("nested").join("plans");
    let report = decoded(&fixture.settle(
        &judgment(),
        &["--apply", "--plan-dir", plans.to_str().unwrap()],
    ));
    assert_eq!(report["schema"], "concord.issue-settle/v1");
    for name in ["acceptance-plan.json", "close-plan.json"] {
        let value: Value =
            serde_json::from_slice(&std::fs::read(plans.join(name)).unwrap()).unwrap();
        assert!(value.is_object());
    }
}

fn rejected(fixture: &Fixture, plans: &Path) {
    for apply in [false, true] {
        let mut args = vec!["--check-checklist", "--plan-dir", plans.to_str().unwrap()];
        if apply {
            args.push("--apply");
        }
        diagnostic(&fixture.settle(&judgment(), &args), plans);
        unchanged(fixture);
    }
}

#[test]
fn occupied() {
    let fixture = Fixture::open(State::source(false, false));
    let plans = fixture.root.path().join("plans");
    std::fs::write(&plans, "occupied").unwrap();
    rejected(&fixture, &plans);
    rejected(&fixture, &plans.join("nested"));
}

#[test]
fn collision() {
    let fixture = Fixture::open(State::source(false, false));
    let plans = fixture.root.path().join("plans");
    std::fs::create_dir_all(plans.join("close-plan.json")).unwrap();
    rejected(&fixture, &plans);
}

#[cfg(any(unix, windows))]
#[test]
fn symlink() {
    let fixture = Fixture::open(State::source(false, false));
    let target = fixture.root.path().join("target");
    std::fs::create_dir_all(target.join("existing")).unwrap();
    let plans = fixture.root.path().join("plans");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &plans).unwrap();
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_dir(&target, &plans) {
        if error.raw_os_error() == Some(1314) {
            return;
        }
        panic!("{error}");
    }
    rejected(&fixture, &plans);
    rejected(&fixture, &plans.join("existing").join("new"));
}
