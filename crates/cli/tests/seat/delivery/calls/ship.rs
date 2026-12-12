use super::super::execution::unix::{git, repository, text};
use super::super::spawn::{self, Server};
use super::provider::{consume, serve, tool};
use super::settled::open;
use super::unix::{attached, guard, refused, success};
use serde_json::Value;
use std::path::Path;
use std::process::{Output, Stdio};

pub(super) fn invoke(space: &Path, server: Option<&Server>, extra: &[&str]) -> Output {
    let mut command = spawn::concord(space);
    if let Some(server) = server {
        server.attach(&mut command);
    }
    command
        .args(["--home", space.to_str().expect("root"), "--json"])
        .args([
            "issue",
            "ship",
            "PerishLab/probe#1",
            "--observe-timeout",
            "1",
        ])
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run ship")
}

fn setup(space: &Path, claims: &[&str], commit: bool, prove: bool) -> Server {
    success(space, &["issue", "bootstrap"]);
    let server = serve(space, "PerishLab/probe", "R_probe");
    attached(space, &server, &["issue", "attach", "PerishLab/probe#1"]);
    let source = repository(space, "PerishLab/probe");
    attached(
        space,
        &server,
        &[
            "integration",
            "register",
            "PerishLab/probe",
            "--path",
            source.to_str().expect("source"),
        ],
    );
    let mut start = vec!["member", "start", "PerishLab/probe#1", "--revision", "0"];
    for claim in claims {
        start.push("--claim");
        start.push(claim);
    }
    attached(space, &server, &start);
    let remote = space.join("remote.git");
    let rewrite = format!("url.{}.insteadOf", remote.display());
    git(&source, &["config", "--unset-all", &rewrite]);
    let ssh = tool(
        space,
        "ssh",
        format!(
            "for last; do :; done\nexec sh -c \"$(printf '%s' \"$last\" | sed \"s|'/PerishLab/probe'|'{}'|\")\"",
            remote.display()
        ),
    );
    git(
        &source,
        &[
            "remote",
            "set-url",
            "origin",
            "ssh://git@github.com/PerishLab/probe",
        ],
    );
    git(
        &source,
        &["config", "core.sshCommand", ssh.to_str().expect("ssh")],
    );
    git(&source, &["config", "ssh.variant", "simple"]);
    if commit {
        let member = space.join("workspace/issues/I_delivery/worktree");
        std::fs::write(member.join("topic.md"), "shipped\n").expect("delta");
        git(&member, &["add", "topic.md"]);
        git(&member, &["commit", "-m", "delivery"]);
        guard(&member, "PerishLab/probe");
        if prove {
            let revision = super::settled::revision(space);
            success(
                space,
                &[
                    "member",
                    "prove",
                    "PerishLab/probe#1",
                    "--revision",
                    &revision,
                ],
            );
        }
    }
    server
}

#[test]
fn grammar() {
    let fixture = tempfile::tempdir().expect("fixture");
    let output = spawn::concord(fixture.path())
        .args(["issue", "ship", "--help"])
        .output()
        .expect("help");
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("--narrow"));
    assert!(help.contains("--plan-out"));
    assert!(help.contains("--no-wait"));
    assert!(help.contains("concord issue delivery land"));
}

#[test]
fn narrow() {
    let fixture = tempfile::tempdir().expect("fixture");
    let space = fixture.path();
    let server = setup(space, &["topic.md", "extra.md"], true, false);
    let plan = space.join("out/delivery.json");
    let output = invoke(
        space,
        Some(&server),
        &["--narrow", "--plan-out", plan.to_str().expect("plan")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("ship JSON");
    assert_eq!(report["schema"], "concord.issue-ship/v1");
    assert_eq!(report["narrowed"], true);
    assert_eq!(report["claims"], serde_json::json!(["topic.md"]));
    assert_eq!(report["proved"], true);
    assert_eq!(report["merged"], true);
    assert_eq!(report["delivery"]["released"], true);
    assert!(plan.is_file());
    let saved: Value = serde_json::from_slice(&std::fs::read(&plan).expect("read")).expect("plan");
    assert_eq!(saved["version"], 2);
    assert_eq!(
        saved["plan"]["member"]["claims"],
        serde_json::json!(["topic.md"])
    );
    assert!(!space.join("workspace/issues/I_delivery/worktree").exists());
    assert_eq!(
        text(&space.join("source"), &["rev-parse", "HEAD"]),
        report["delivery"]["integration"]["head"]
            .as_str()
            .expect("head")
    );
}

#[test]
fn skip() {
    let fixture = tempfile::tempdir().expect("fixture");
    let space = fixture.path();
    let server = setup(space, &["topic.md"], true, true);
    let output = invoke(space, Some(&server), &["--narrow-to-diff"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("ship JSON");
    assert_eq!(report["narrowed"], false);
    assert_eq!(report["proved"], false);
    assert_eq!(report["merged"], true);
}

#[test]
fn preflight() {
    let fixture = tempfile::tempdir().expect("fixture");
    let space = fixture.path();
    let server = setup(space, &["topic.md"], false, false);
    refused(&invoke(space, Some(&server), &[]), "concord.ship.empty");

    let member = space.join("workspace/issues/I_delivery/worktree");
    std::fs::write(member.join("topic.md"), "dirty\n").expect("dirty");
    refused(&invoke(space, Some(&server), &[]), "concord.member.dirty");
    git(&member, &["add", "topic.md"]);
    git(&member, &["commit", "-m", "delivery"]);

    let source = space.join("source");
    std::fs::write(source.join("stray.txt"), "dirty\n").expect("dirty source");
    refused(&invoke(space, Some(&server), &[]), "concord.member.source");
    std::fs::remove_file(source.join("stray.txt")).expect("clean source");

    refused(
        &invoke(space, Some(&server), &["--forge", "forgejo"]),
        "concord.delivery.adaptor",
    );
    refused(
        &invoke(space, Some(&server), &["--review", "review.json"]),
        "concord.delivery.review",
    );
    assert!(!space.join("pull-state").exists());
}

#[test]
fn pending() {
    let fixture = tempfile::tempdir().expect("fixture");
    let space = fixture.path();
    let server = open(space);
    std::fs::write(space.join("checks-pending"), "1").expect("pending");
    let output = invoke(space, Some(&server), &["--no-wait"]);
    assert_eq!(output.status.code(), Some(3));
    let report: Value = serde_json::from_slice(&output.stdout).expect("pending JSON");
    assert_eq!(report["schema"], "concord.issue-ship-pending/v1");
    assert_eq!(report["status"], "pending");
    assert_eq!(report["cookbook"], "concord.delivery.pending");
    assert!(
        report["resume"]
            .as_str()
            .expect("resume")
            .contains("concord issue delivery land")
    );
    let saved = Path::new(report["plan"].as_str().expect("saved plan"));
    assert!(saved.is_file());
    assert!(space.join("workspace/issues/I_delivery/worktree").is_dir());

    let resumed = land(space, &server, saved);
    assert!(
        resumed.status.success(),
        "{}",
        String::from_utf8_lossy(&resumed.stderr)
    );
    let landed: Value = serde_json::from_slice(&resumed.stdout).expect("landed JSON");
    assert_eq!(landed["merged"], true);
    assert_eq!(landed["released"], true);
}

#[test]
fn failure() {
    let fixture = tempfile::tempdir().expect("fixture");
    let space = fixture.path();
    let server = open(space);
    std::fs::write(space.join("fail-create"), "one\n").expect("fail create");
    let plan = space.join("retained.json");
    let output = invoke(
        space,
        Some(&server),
        &["--plan-out", plan.to_str().expect("plan")],
    );
    refused(&output, "concord.delivery.provider");
    let error: Value = serde_json::from_slice(&output.stderr).expect("error JSON");
    let message = error["error"]["message"].as_str().expect("message");
    assert!(message.contains("concord issue brief"), "{message}");
    assert!(
        !message.contains("concord issue delivery land"),
        "{message}"
    );
    let details = &error["error"]["details"];
    assert_eq!(details["plan"], plan.to_str().expect("path"));
    assert_eq!(details["recovery"]["state"], "inspect");
    assert!(details.get("resume").is_none());
    assert!(details.get("envelope").is_none());
    assert!(plan.is_file());
    assert!(!space.join("fail-create").exists());
    let bytes = std::fs::read(&plan).expect("plan bytes");
    let resumed = consume(space, Some(&server), &bytes);
    assert!(
        resumed.status.success(),
        "{}",
        String::from_utf8_lossy(&resumed.stderr)
    );
}

fn land(space: &Path, server: &Server, plan: &Path) -> Output {
    let mut command = spawn::concord(space);
    server.attach(&mut command);
    command
        .args(["--home", space.to_str().expect("root"), "--json"])
        .args([
            "issue",
            "delivery",
            "land",
            "PerishLab/probe#1",
            "--plan",
            plan.to_str().expect("plan"),
            "--observe-timeout",
            "1",
        ])
        .output()
        .expect("resume land")
}
