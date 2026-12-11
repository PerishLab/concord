use super::super::start::world;
use super::member;
use std::process::Command;

const PROBE: &str = "CONCORD_MEMBER_CLEANUP_PROBE";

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
