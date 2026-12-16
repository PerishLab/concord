use super::Cleanup;
use crate::{Admission, Coordinate, Seat, git};
use keel::adapt::db::Sqlite;
use keel::wire::Wire;

#[path = "closing.rs"]
mod closing;

#[tokio::test(flavor = "current_thread")]
async fn unchanged() {
    failure(false).await;
}

#[tokio::test(flavor = "current_thread")]
async fn landed() {
    failure(true).await;
}

async fn failure(changed: bool) {
    let temp = tempfile::tempdir().expect("fixture");
    let source = temp.path().join("source");
    let path = temp.path().join("member");
    std::fs::create_dir(&source).expect("source");
    let repo = git::at(&source);
    repo.run(&["init", "-b", "main"]).expect("init");
    repo.run(&["config", "user.name", "Concord Test"])
        .expect("name");
    repo.run(&["config", "user.email", "concord@example.invalid"])
        .expect("email");
    std::fs::write(source.join("README.md"), "base").expect("base");
    repo.run(&["add", "README.md"]).expect("stage");
    repo.run(&["commit", "-m", "base"]).expect("commit");
    repo.add(&path, "task/1", false).expect("Member");
    if changed {
        std::fs::write(path.join("README.md"), "landed").expect("change");
        git::at(&path).run(&["add", "README.md"]).expect("stage");
        git::at(&path)
            .run(&["commit", "-m", "landed"])
            .expect("commit");
        repo.run(&["merge", "--ff-only", "task/1"]).expect("landed");
    }
    let head = git::at(&path).head().expect("head");
    let seat = Seat::new(temp.path());
    let estate = seat.bootstrap().await.expect("estate");
    let issue = Coordinate::parse("PerishLab/concord#1").expect("Issue");
    estate
        .admit(&Admission {
            node: "I_cleanup".into(),
            coordinate: issue.clone(),
        })
        .await
        .expect("Anchor");
    let anchor = estate.issue(&issue).await.expect("Anchor");
    let mut wire = Sqlite::file(seat.database()).await.expect("fixture wire");
    wire.script("CREATE TRIGGER refuse_cleanup BEFORE UPDATE ON Anchor BEGIN SELECT RAISE(ABORT, 'injected cleanup database failure'); END").await.expect("database failure injection");
    drop(wire);
    let cleanup = Cleanup {
        source: &source,
        path: &path,
        branch: "task/1",
        head: &head,
    };
    let change = async {
        assert!(
            !path.exists(),
            "external cleanup must precede the failing batch"
        );
        estate
            .core
            .batch(async |tx| tx.set("Anchor", anchor.key, &[("revision", "1")]).await)
            .await
            .map_err(crate::estate::fault)
    };
    let error = if changed {
        cleanup.settle(change).await
    } else {
        cleanup.complete(change).await
    }
    .expect_err("deterministic Keel batch failure");
    assert_eq!(error.code(), "concord.member.cleanup");
    assert!(
        error
            .message()
            .contains("injected cleanup database failure")
    );
    assert_eq!(
        estate
            .issue(&issue)
            .await
            .expect("retained Anchor")
            .revision,
        0
    );
    assert!(error.message().contains("original Member restored"));
    assert_eq!(git::at(&path).head().expect("restored head"), head);
    assert_eq!(git::at(&path).branch().expect("branch"), "task/1");
    assert!(repo.registered(&path).expect("registered"));
    assert!(git::at(&path).clean().expect("clean"));
    cleanup.restore().expect("repeated restoration");
}

#[cfg(windows)]
#[test]
fn occupied() {
    let temp = tempfile::tempdir().expect("fixture");
    let source = temp.path().join("source");
    let path = temp.path().join("member");
    std::fs::create_dir(&source).expect("source");
    let repo = git::at(&source);
    repo.run(&["init", "-b", "main"]).expect("init");
    repo.run(&["config", "user.name", "Concord Test"])
        .expect("name");
    repo.run(&["config", "user.email", "concord@example.invalid"])
        .expect("email");
    std::fs::write(source.join("README.md"), "base").expect("base");
    repo.run(&["add", "README.md"]).expect("stage");
    repo.run(&["commit", "-m", "base"]).expect("commit");
    repo.add(&path, "task/1", false).expect("Member");
    let head = git::at(&path).head().expect("head");
    use std::io::BufRead;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut occupant = Command::new("cmd.exe")
        .args(["/d", "/q", "/c", "echo ready & set /p hold="])
        .creation_flags(0x08000000)
        .current_dir(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("directory occupant");
    let mut ready = String::new();
    let observed = std::io::BufReader::new(occupant.stdout.take().expect("occupant output"))
        .read_line(&mut ready);
    let removal = Command::new("git")
        .arg("-C")
        .arg(&source)
        .args(["worktree", "remove"])
        .arg(&path)
        .output();
    occupant.kill().expect("stop occupant");
    occupant.wait().expect("reap occupant");
    observed.expect("occupant handshake");
    assert_eq!(ready.trim(), "ready");
    let output = removal.expect("occupied removal");
    assert!(
        !output.status.success(),
        "Windows must refuse deleting the confirmed occupant's cwd"
    );
    assert!(
        !repo
            .registered(&path)
            .expect("registration removed before directory failure")
    );
    Cleanup {
        source: &source,
        path: &path,
        branch: "task/1",
        head: &head,
    }
    .restore()
    .expect("native recovery of partial Windows removal");
    assert_eq!(git::at(&path).head().expect("head"), head);
    assert!(repo.registered(&path).expect("restored registration"));
    assert!(git::at(&path).clean().expect("restored clean source"));
}

#[test]
fn windows() {
    use super::super::directory::within;
    use std::path::Path;

    let worktree = Path::new(r"C:\Users\Dev\AppData\Local\concord\workspace\issues\I_abc\worktree");
    let verbatim =
        Path::new(r"\\?\C:\Users\Dev\AppData\Local\concord\workspace\issues\I_abc\worktree");

    assert!(within(worktree, verbatim, true));
    assert!(within(verbatim, worktree, true));
    assert!(within(
        Path::new(r"c:\users\dev\appdata\local\concord\workspace\issues\i_abc\worktree\crates\lib"),
        verbatim,
        true
    ));
    assert!(within(
        Path::new(r"C:\Users\Dev\AppData\Local\concord\workspace\issues\I_abc\worktree\sub\.."),
        worktree,
        true
    ));
    assert!(within(
        Path::new(r"\\?\UNC\server\share\issues\I_abc\worktree\nested"),
        Path::new(r"\\SERVER\Share\issues\I_abc\worktree"),
        true
    ));

    assert!(!within(
        Path::new(r"C:\Users\Dev\AppData\Local\concord\workspace\issues\I_abc\worktree-sibling"),
        worktree,
        true
    ));
    assert!(!within(
        Path::new(r"C:\Users\Dev\AppData\Local\concord\workspace\issues\I_other\worktree"),
        worktree,
        true
    ));
    assert!(!within(
        Path::new(r"C:\Users\Dev\AppData\Local\concord\workspace\issues\I_abc"),
        worktree,
        true
    ));
    assert!(!within(
        Path::new(r"C:\Users\Dev\AppData\Local\concord\workspace\issues\I_abc\worktree\.."),
        worktree,
        true
    ));
    assert!(!within(Path::new(r"C:\Users\Dev\repo"), worktree, true));
}

#[test]
fn unix() {
    use super::super::directory::within;
    use std::path::Path;

    let worktree = Path::new("/home/dev/concord/workspace/issues/I_abc/worktree");
    assert!(within(worktree, worktree, false));
    assert!(within(
        Path::new("/home/dev/concord/workspace/issues/I_abc/worktree/crates/lib"),
        worktree,
        false
    ));
    assert!(!within(
        Path::new("/home/dev/concord/workspace/issues/I_abc/Worktree"),
        worktree,
        false
    ));
    assert!(!within(
        Path::new("/home/dev/concord/workspace/issues/I_abc/worktree-other"),
        worktree,
        false
    ));
    assert!(!within(
        Path::new("/home/dev/concord/workspace/issues/I_abc"),
        worktree,
        false
    ));
}

#[test]
fn preflight() {
    let temp = tempfile::tempdir().expect("fixture");
    let worktree = temp.path().join("issues").join("I_abc").join("worktree");
    let nested = worktree.join("crates").join("lib");
    let sibling = temp.path().join("issues").join("I_other").join("worktree");
    let integration = temp.path().join("repo");
    std::fs::create_dir_all(&nested).expect("nested");
    std::fs::create_dir_all(&sibling).expect("sibling");
    std::fs::create_dir_all(&integration).expect("integration");

    for occupied in [&worktree, &nested] {
        let error = super::super::directory::check(occupied, &worktree)
            .expect_err("inside worktree refused");
        assert_eq!(error.code(), "concord.member.cwd");
        assert!(
            error.message().contains(&worktree.display().to_string()),
            "{}",
            error.message()
        );
        assert!(error.message().contains("issue ship"));
        assert!(error.message().contains("delivery land"));
        assert!(error.message().contains("member release"));
        let details = error.details().expect("details");
        assert!(details.get("current").is_some());
        assert!(details.get("worktree").is_some());
    }

    super::super::directory::check(&sibling, &worktree).expect("sibling allowed");
    super::super::directory::check(&integration, &worktree).expect("integration allowed");
    super::super::directory::check(worktree.parent().expect("issue dir"), &worktree)
        .expect("enclosing issue dir allowed");
    super::super::directory::check(temp.path(), &worktree).expect("external dir allowed");
}
