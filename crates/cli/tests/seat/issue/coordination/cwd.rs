use super::super::spawn::{self, Reply, Server};
use concord_core::delivery::{Authority, Candidate, Member, Plan, SCHEMA};
use concord_core::{
    Admission, Coordinate, Integration, Proof, Proving, Register, Repository, Seat, Start,
};
use plumb::delivery::{Narrative, Snapshot, native::Evidence};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

struct Fixture {
    temp: tempfile::TempDir,
    home: PathBuf,
    source: PathBuf,
    worktree: PathBuf,
    nested: PathBuf,
    space: String,
    branch: String,
    base: String,
    head: String,
    tree: String,
    proof: Proof,
    issue: Coordinate,
}

impl Fixture {
    async fn new(landed: bool) -> Self {
        let temp = tempfile::tempdir().expect("fixture");
        let home = temp.path().join("space");
        let remote = temp.path().join("remote.git");
        let source = temp.path().join("repo");
        std::fs::create_dir_all(&source).expect("source dir");
        let url = "https://github.com/PerishLab/probe.git";
        let redirect = format!("url.{}.insteadOf", remote.display());
        git(
            temp.path(),
            &["init", "--bare", remote.to_str().expect("remote")],
        );
        for args in [
            &["init", "-b", "main"][..],
            &["config", "user.name", "Concord Test"],
            &["config", "user.email", "concord@example.invalid"],
            &["remote", "add", "origin", url],
            &["config", &redirect, url],
        ] {
            git(&source, args);
        }
        std::fs::write(source.join("topic.md"), "base\n").expect("base");
        for args in [
            &["add", "topic.md"][..],
            &["commit", "-m", "base"],
            &["push", "-u", "origin", "main"],
        ] {
            git(&source, args);
        }
        let base = git(&source, &["rev-parse", "HEAD"]);
        let estate = Seat::new(&home).bootstrap().await.expect("bootstrap");
        let space = estate.identity().to_string();
        let repository = Repository::parse("PerishLab/probe").expect("repository");
        estate
            .register(&Register {
                node: "R_probe".into(),
                repository,
                path: source.clone(),
            })
            .await
            .expect("register");
        let issue = Coordinate::parse("PerishLab/probe#1").expect("issue");
        estate
            .admit(&Admission {
                node: "I_cwd".into(),
                coordinate: issue.clone(),
            })
            .await
            .expect("admit");
        let started = estate
            .start(&Start {
                issue: issue.clone(),
                node: "I_cwd".into(),
                stable: "R_probe".into(),
                kind: "Task".into(),
                claims: vec!["topic.md".into()],
                revision: 0,
            })
            .await
            .expect("start");
        let branch = started.member.branch;
        let worktree = home.join(r"workspace\issues\I_cwd\worktree");
        let nested = worktree.join(r"crates\sub");
        std::fs::create_dir_all(&nested).expect("nested");
        std::fs::write(worktree.join("topic.md"), "updated\n").expect("update");
        git(&worktree, &["add", "topic.md"]);
        git(&worktree, &["commit", "-m", "update topic"]);
        let head = git(&worktree, &["rev-parse", "HEAD"]);
        let tree = git(&worktree, &["rev-parse", "HEAD^{tree}"]);
        let proof = estate
            .prove(&Proving {
                issue: issue.clone(),
                revision: 1,
            })
            .await
            .expect("prove")
            .proof
            .expect("proof");
        if landed {
            git(&source, &["merge", "--ff-only", &branch]);
            git(&source, &["push", "origin", "main"]);
        }
        Self {
            temp,
            home,
            source,
            worktree,
            nested,
            space,
            branch,
            base,
            head,
            tree,
            proof,
            issue,
        }
    }

    fn plan(&self) -> PathBuf {
        let root = self.source.canonicalize().expect("canonical source");
        let common = self.source.join(".git").canonicalize().expect("common");
        let repository = Repository::parse("PerishLab/probe").expect("repository");
        let plan = Plan {
            schema: SCHEMA.into(),
            space: self.space.clone(),
            issue: self.issue.clone(),
            node: "I_cwd".into(),
            revision: 2,
            member: Member {
                key: 1,
                integration: Integration {
                    key: 1,
                    repository,
                    node: "R_probe".into(),
                    path: root.display().to_string(),
                    common: common.display().to_string(),
                    remote: "origin".into(),
                    branch: "main".into(),
                },
                branch: self.branch.clone(),
                base: self.base.clone(),
                claims: vec!["topic.md".into()],
            },
            boundary: self.proof.clone(),
            authority: Authority::Wharf {
                evidence: Evidence {
                    authority: "concord.wharf-native/v1".into(),
                    source: self.head.clone(),
                    tree: self.tree.clone(),
                    digest: "0".repeat(64),
                },
            },
            delivery: Candidate {
                root,
                repository: "PerishLab/probe".into(),
                issue: Snapshot {
                    node: "I_cwd".into(),
                    repository: "PerishLab/probe".into(),
                    number: 1,
                    url: "https://github.com/PerishLab/probe/issues/1".into(),
                    title: "probe".into(),
                    state: "OPEN".into(),
                    kind: "Task".into(),
                    updated: "2026-09-28T00:00:00Z".into(),
                    parent: None,
                    children: Vec::new(),
                    blockers: Vec::new(),
                    blocking: Vec::new(),
                },
                observed: 1,
                base: "main".into(),
                target: self.base.clone(),
                branch: self.branch.clone(),
                projection: "delivery/1".into(),
                source: self.head.clone(),
                candidate: self.head.clone(),
                pull: Narrative {
                    title: "probe".into(),
                    body: "Closes #1".into(),
                },
            },
            acceptance: None,
        };
        let envelope = json!({
            "version": 2,
            "forge": {
                "kind": "github",
                "host": "github.com",
                "repository": "PerishLab/probe",
                "node": "R_probe"
            },
            "plan": plan,
        });
        let path = self.temp.path().join("plan.json");
        std::fs::write(&path, serde_json::to_vec_pretty(&envelope).expect("plan")).expect("write");
        path
    }

    fn run(&self, cwd: &Path, server: Option<&Server>, args: &[&str]) -> std::process::Output {
        let mut command = spawn::concord(self.temp.path());
        if let Some(server) = server {
            server.attach(&mut command);
        }
        command
            .current_dir(cwd)
            .args(["--home", self.home.to_str().expect("home"), "--json"])
            .args(args)
            .output()
            .expect("run concord")
    }
}

fn server() -> (Server, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    let mock = Server::start(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        Reply::status(500, json!({"message": "unexpected remote request"}))
    });
    (mock, hits)
}

fn refused(result: &std::process::Output, worktree: &Path) {
    assert!(!result.status.success(), "expected refusal");
    let payload: Value = serde_json::from_slice(&result.stderr).expect("error json");
    assert_eq!(payload["error"]["code"], "concord.member.cwd");
    let message = payload["error"]["message"].as_str().expect("message");
    assert!(
        message.contains(&worktree.display().to_string()),
        "message did not name worktree: {message}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn release() {
    let fixture = Fixture::new(true).await;
    let args = [
        "member",
        "release",
        "PerishLab/probe#1",
        "--revision",
        "2",
        "--apply",
    ];
    for occupied in [&fixture.worktree, &fixture.nested] {
        refused(&fixture.run(occupied, None, &args), &fixture.worktree);
        assert!(fixture.worktree.exists(), "worktree must remain intact");
    }
    let ok = fixture.run(&fixture.source, None, &args);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(!fixture.worktree.exists(), "worktree must be removed");
}

#[tokio::test(flavor = "current_thread")]
async fn ship() {
    let fixture = Fixture::new(false).await;
    let (mock, hits) = server();
    for occupied in [&fixture.worktree, &fixture.nested] {
        let result = fixture.run(
            occupied,
            Some(&mock),
            &["issue", "ship", "PerishLab/probe#1"],
        );
        refused(&result, &fixture.worktree);
        assert_eq!(hits.load(Ordering::SeqCst), 0);
        assert!(fixture.worktree.exists());
    }
}

#[tokio::test(flavor = "current_thread")]
async fn land() {
    let fixture = Fixture::new(false).await;
    let file = fixture.plan();
    let path = file.to_str().expect("plan path");
    let (mock, hits) = server();
    let args = [
        "issue",
        "delivery",
        "land",
        "PerishLab/probe#1",
        "--authority",
        "wharf-native",
        "--plan",
        path,
    ];
    for occupied in [&fixture.worktree, &fixture.nested] {
        refused(
            &fixture.run(occupied, Some(&mock), &args),
            &fixture.worktree,
        );
        assert_eq!(hits.load(Ordering::SeqCst), 0);
        assert!(fixture.worktree.exists());
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let result = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("git");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8_lossy(&result.stdout).trim().to_string()
}
