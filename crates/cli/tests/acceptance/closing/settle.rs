use super::super::world::{decoded, refused};
use super::fixture::output;
use super::wire::State;
use crate::spawn::Server;
use concord_core::acceptance::{Marker, digest};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Output;
use std::sync::{Arc, Mutex};

pub(super) struct Fixture {
    pub(super) root: tempfile::TempDir,
    server: Server,
    pub(super) state: Arc<Mutex<State>>,
}

impl Fixture {
    pub(super) fn open(state: State) -> Self {
        let root = tempfile::tempdir().unwrap();
        let shared = Arc::new(Mutex::new(state));
        let inner = Arc::clone(&shared);
        let server = Server::start(move |request| inner.lock().unwrap().handle(request));
        Self {
            root,
            server,
            state: shared,
        }
    }

    pub(super) fn summary(&self) -> Value {
        self.state.lock().unwrap().summary()
    }

    pub(super) fn settle(&self, input: &Value, extra: &[&str]) -> Output {
        let mut command = crate::spawn::concord(self.root.path());
        self.server.attach(&mut command);
        command
            .current_dir(self.root.path())
            .env("CODEX_THREAD_ID", "01a0ebb1-3075-7d03-bdfe-291998dd6cbe")
            .arg("--home")
            .arg(self.root.path().join("deliberately-unavailable-estate"))
            .args([
                "--json",
                "issue",
                "settle",
                "PerishLab/concord#83",
                "--input",
                "-",
            ])
            .args(extra);
        output(command, Some(input))
    }

    pub(super) fn recover(&self, plan: &Path) -> Output {
        let mut command = crate::spawn::concord(self.root.path());
        self.server.attach(&mut command);
        command.args([
            "--home",
            "/deliberately-unavailable-estate",
            "--json",
            "issue",
            "close",
            "recover",
            "PerishLab/concord#83",
            "--input",
            plan.to_str().unwrap(),
        ]);
        output(command, None)
    }
}

pub(super) fn judgment() -> Value {
    json!({
        "prose": "Reviewed merged source change against every Issue condition.",
        "judgment": "satisfied",
        "verification": "manual",
        "evidence": ["https://example.org/source"],
        "remaining": [],
        "release": null,
    })
}

#[test]
fn grammar() {
    let scratch = tempfile::tempdir().unwrap();
    let output = crate::spawn::concord(scratch.path())
        .args(["issue", "settle", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("--input"));
    assert!(help.contains("--check-checklist"));
    assert!(help.contains("--plan-dir"));
    assert!(help.contains("--apply"));
    assert!(help.contains("<authority>/v1/releases/stable/<marker>/distribution.json"));
    assert!(help.contains("authority.record"));
}

#[test]
fn preview() {
    let fixture = Fixture::open(State::source(true, false));
    let report = decoded(&fixture.settle(&judgment(), &[]));
    assert_eq!(report["schema"], "concord.issue-settle-preview/v1");
    assert_eq!(report["apply"], false);
    assert_eq!(report["steps"]["checklist"]["action"], "skip");
    assert_eq!(report["steps"]["acceptance"]["action"], "publish");
    assert!(report["steps"]["acceptance"]["plan"].is_object());
    assert_eq!(report["steps"]["close"]["action"], "close");
    let state = fixture.summary();
    assert_eq!(state["amends"], 0);
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 0);
}

#[test]
fn applied() {
    let fixture = Fixture::open(State::source(true, false));
    let plans = fixture.root.path().join("plans");
    let report = decoded(&fixture.settle(
        &judgment(),
        &["--apply", "--plan-dir", plans.to_str().unwrap()],
    ));
    assert_eq!(report["schema"], "concord.issue-settle/v1");
    assert_eq!(report["checklist"]["updated"], false);
    assert_eq!(report["acceptance"]["action"], "published");
    assert_eq!(report["closure"]["outcome"], "confirmed-closed");
    assert!(plans.join("acceptance-plan.json").is_file());
    assert!(plans.join("close-plan.json").is_file());
    let state = fixture.summary();
    assert_eq!(state["amends"], 0);
    assert_eq!(state["posts"], 1);
    assert_eq!(state["closes"], 1);
    assert_eq!(state["closed"], true);
}

#[test]
fn checklist() {
    let fixture = Fixture::open(State::source(false, false));
    refused(
        &fixture.settle(&judgment(), &["--apply"]),
        "concord.settle.checklist",
    );
    assert_eq!(fixture.summary()["amends"], 0);

    let plans = fixture.root.path().join("plans");
    let report = decoded(&fixture.settle(
        &judgment(),
        &[
            "--check-checklist",
            "--apply",
            "--plan-dir",
            plans.to_str().unwrap(),
        ],
    ));
    assert_eq!(report["checklist"]["updated"], true);
    assert_eq!(report["checklist"]["checked"], 2);
    assert_eq!(report["acceptance"]["action"], "published");
    assert_eq!(report["closure"]["outcome"], "confirmed-closed");
    let state = fixture.summary();
    assert_eq!(state["amends"], 1);
    assert_eq!(state["posts"], 1);
    assert_eq!(state["closes"], 1);
    let body = state["body"].as_str().unwrap();
    assert!(!body.contains("- [ ] "));
    let saved: Value =
        serde_json::from_slice(&std::fs::read(plans.join("acceptance-plan.json")).unwrap())
            .unwrap();
    let comment = saved["plan"]["intent"]["body"].as_str().unwrap();
    let Some(Marker::Closure { review, .. }) = Marker::parse(comment).unwrap() else {
        panic!("expected closure marker");
    };
    assert_eq!(review, digest(body));
}

#[test]
fn reused() {
    let fixture = Fixture::open(State::source(true, true));
    let report = decoded(&fixture.settle(&judgment(), &["--apply"]));
    assert_eq!(report["acceptance"]["action"], "reused");
    assert_eq!(report["closure"]["outcome"], "confirmed-closed");
    let state = fixture.summary();
    assert_eq!(state["amends"], 0);
    assert_eq!(state["posts"], 0);
    assert_eq!(state["closes"], 1);
}
