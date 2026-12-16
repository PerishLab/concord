use super::super::start::world;
use super::member;
#[cfg(windows)]
use concord_core::{Proving, Release};
use std::process::Command;

const PROBE: &str = "CONCORD_MEMBER_CLEANUP_PROBE";
#[cfg(windows)]
const RELEASE: &str = "CONCORD_MEMBER_RELEASE_CWD_PROBE";

#[tokio::test(flavor = "current_thread")]
async fn confined() {
    if std::env::var_os(PROBE).is_some() {
        remove().await;
        return;
    }
    let output = Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", "work::completion::directory::confined"])
        .env(PROBE, "1")
        .output()
        .expect("isolated cleanup probe");
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{report}");
    assert!(report.contains("1 passed"), "{report}");
}

async fn remove() {
    let origin = std::env::current_dir().expect("probe directory");
    for inside in [false, true] {
        let world = world().await;
        let (request, worktree) = member(&world).await;
        let root = worktree.parent().expect("Issue directory");
        let nested = worktree.join("nested");
        std::fs::create_dir(&nested).expect("nested directory");
        std::env::set_current_dir(if inside { &nested } else { root }).expect("enter Issue seat");
        let release = world.estate.finish(&request).await;
        let current = std::env::current_dir();
        std::env::set_current_dir(&origin).expect("restore probe directory");

        assert_eq!(release.expect("cleanup from inside the Issue seat"), 2);
        assert_eq!(
            current
                .expect("departed directory")
                .canonicalize()
                .expect("current path"),
            world.source.canonicalize().expect("Integration path")
        );
        assert!(!root.exists());
        assert!(world.estate.inspect().await.expect("audit").agrees());
    }
}

#[cfg(windows)]
#[tokio::test(flavor = "current_thread")]
async fn release() {
    if std::env::var_os(RELEASE).is_some() {
        released().await;
        return;
    }
    let output = Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", "work::completion::directory::release"])
        .env(RELEASE, "1")
        .output()
        .expect("isolated release cwd probe");
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{report}");
    assert!(report.contains("1 passed"), "{report}");
}

#[cfg(windows)]
async fn released() {
    let origin = std::env::current_dir().expect("probe directory");
    let world = world().await;
    let (finish, worktree) = member(&world).await;
    let nested = worktree.join("nested");
    std::fs::create_dir(&nested).expect("nested directory");
    std::fs::write(worktree.join("README.md"), "landed change").expect("write");
    for args in [
        &["add", "README.md"][..],
        &["commit", "-m", "landed change"][..],
    ] {
        let status = Command::new("git")
            .current_dir(&worktree)
            .args(args)
            .status()
            .expect("git in worktree");
        assert!(status.success());
    }
    world
        .estate
        .prove(&Proving {
            issue: finish.issue.clone(),
            revision: 1,
        })
        .await
        .expect("prove");
    let branch = world
        .estate
        .member(&finish.issue)
        .await
        .expect("member")
        .branch;
    for args in [
        &["merge", "--ff-only", &branch][..],
        &["push", "origin", "main"][..],
    ] {
        let status = Command::new("git")
            .current_dir(&world.source)
            .args(args)
            .status()
            .expect("advance landed integration");
        assert!(status.success());
    }

    let request = Release {
        issue: finish.issue.clone(),
        revision: 2,
    };
    for occupied in [&worktree, &nested] {
        std::env::set_current_dir(occupied).expect("enter worktree");
        let error = world
            .estate
            .release(&request)
            .await
            .expect_err("Windows preflight must refuse cwd inside worktree");
        std::env::set_current_dir(&origin).expect("restore probe directory");
        assert_eq!(error.code(), "concord.member.cwd");
        assert!(worktree.exists(), "worktree must remain intact on refusal");
        assert_eq!(
            world
                .estate
                .issue(&finish.issue)
                .await
                .expect("anchor")
                .revision,
            2
        );
    }

    std::env::set_current_dir(&world.source).expect("enter integration root");
    let revision = world
        .estate
        .release(&request)
        .await
        .expect("release from integration root must succeed");
    std::env::set_current_dir(&origin).expect("restore probe directory");
    assert_eq!(revision, 3);
    assert!(!worktree.exists());
    assert!(world.estate.inspect().await.expect("audit").agrees());
}
