use super::super::execution::unix::{repository, text};
use super::super::spawn::{self, Server};
use super::fixture::Native;
use super::provider::serve;
use super::unix::{attached, refused, success};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const TRANSIENT: &str = "kex_exchange_identification: read: Connection reset by peer\nfatal: Could not read from remote repository.\n";
const DENIED: &str = "git@github.com: Permission denied (publickey).\nfatal: Could not read from remote repository.\n";
const MISSING: &str = "fatal: couldn't find remote ref main\n";

struct Shim {
    state: PathBuf,
    path: OsString,
}

impl Shim {
    fn new(root: &Path) -> Self {
        let bin = root.join("shim-bin");
        let state = root.join("shim-state");
        std::fs::create_dir_all(&bin).expect("shim bin");
        std::fs::create_dir_all(&state).expect("shim state");
        let real = binary();
        let real = real.to_str().expect("real git").replace('\'', "'\\''");
        let dir = state.to_str().expect("state dir").replace('\'', "'\\''");
        let script = format!(
            "#!/bin/sh\n\
             real='{real}'\n\
             state='{dir}'\n\
             cmd=\"\"\n\
             skip=0\n\
             for arg in \"$@\"; do\n\
               if [ \"$skip\" -eq 1 ]; then\n\
                 skip=0\n\
                 continue\n\
               fi\n\
               case \"$arg\" in\n\
                 -C|-c|--git-dir|--work-tree) skip=1 ;;\n\
                 -*) ;;\n\
                 *) cmd=\"$arg\"; break ;;\n\
               esac\n\
             done\n\
             if [ -n \"$cmd\" ] && [ -f \"$state/$cmd.fail\" ]; then\n\
               count=0\n\
               if [ -f \"$state/$cmd.count\" ]; then\n\
                 count=$(cat \"$state/$cmd.count\")\n\
               fi\n\
               count=$((count + 1))\n\
               printf '%s' \"$count\" > \"$state/$cmd.count\"\n\
               limit=$(cat \"$state/$cmd.fail\")\n\
               if [ \"$count\" -le \"$limit\" ]; then\n\
                 cat \"$state/$cmd.err\" >&2\n\
                 exit 128\n\
               fi\n\
             fi\n\
             exec \"$real\" \"$@\"\n"
        );
        plumb::testing::executable(&bin.join("git"), script);
        let mut paths = vec![bin];
        paths.extend(std::env::split_paths(
            &std::env::var_os("PATH").expect("PATH"),
        ));
        Self {
            state,
            path: std::env::join_paths(paths).expect("shim PATH"),
        }
    }

    fn fail(&self, command: &str, times: usize, error: &str) {
        std::fs::write(
            self.state.join(format!("{command}.fail")),
            times.to_string(),
        )
        .expect("write fail");
        std::fs::write(self.state.join(format!("{command}.err")), error).expect("write err");
        let _ = std::fs::remove_file(self.state.join(format!("{command}.count")));
    }

    fn count(&self, command: &str) -> usize {
        std::fs::read_to_string(self.state.join(format!("{command}.count")))
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0)
    }
}

fn binary() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").expect("PATH"))
        .map(|dir| dir.join("git"))
        .find(|candidate| candidate.is_file())
        .expect("git on PATH")
}

fn seat(space: &Path) -> Server {
    let coordinate = "PerishLab/probe";
    let issue = format!("{coordinate}#1");
    success(space, &["issue", "bootstrap"]);
    let server = serve(space, coordinate, "R_probe");
    attached(space, &server, &["issue", "attach", &issue]);
    let source = repository(space, coordinate);
    attached(
        space,
        &server,
        &[
            "integration",
            "register",
            coordinate,
            "--path",
            source.to_str().expect("source"),
        ],
    );
    server
}

fn start(space: &Path, server: &Server, shim: &Shim, extra: &[&str]) -> Output {
    let mut command = spawn::concord(space);
    server.attach(&mut command);
    command
        .env("GH_TOKEN", "native-test-sentinel")
        .env("PATH", &shim.path)
        .args(["--home", space.to_str().expect("space"), "--json"])
        .args(extra)
        .args([
            "member",
            "start",
            "PerishLab/probe#1",
            "--claim",
            "topic.md",
            "--revision",
            "0",
        ])
        .output()
        .expect("member start")
}

fn review(seat: &Native<'_>) -> Value {
    json!({
        "schema": "concord.manual-review/v1",
        "verification": "manual",
        "repository": "R_kgDOUsHIOQ",
        "issue": "I_delivery",
        "source": text(&seat.member, &["rev-parse", "HEAD"]),
        "target": text(&seat.source, &["rev-parse", "HEAD"]),
        "tree": text(&seat.member, &["rev-parse", "HEAD^{tree}"]),
        "reason": "Reviewed manual governance change for transport retry test.",
    })
}

fn prepare(seat: &Native<'_>, shim: &Shim, extra: &[&str]) -> Output {
    let input = review(seat);
    let file = seat.space.join("review.json");
    std::fs::write(&file, input.to_string()).expect("review");
    let seen = success(seat.space, &["issue", "show", &seat.issue]);
    seat.command("prepare", "governance-manual")
        .env("PATH", &shim.path)
        .args(extra)
        .args([
            "--revision",
            &seen["anchor"]["revision"].to_string(),
            "--review",
            file.to_str().expect("review"),
        ])
        .output()
        .expect("prepare")
}

fn land(seat: &Native<'_>, shim: &Shim, extra: &[&str], plan: &[u8]) -> Output {
    let mut command: Command = seat.command("land", "governance-manual");
    command
        .env("PATH", &shim.path)
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("land");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(plan)
        .expect("plan");
    child.wait_with_output().expect("complete")
}

#[test]
fn recovers() {
    let first = tempfile::tempdir().expect("start");
    let server = seat(first.path());
    let shim = Shim::new(first.path());
    shim.fail("fetch", 2, TRANSIENT);

    let output = start(first.path(), &server, &shim, &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(shim.count("fetch"), 3);

    let second = tempfile::tempdir().expect("delivery");
    let delivery = Native::governance(second.path(), "R_kgDOUsHIOQ");
    let shim = Shim::new(second.path());
    shim.fail("ls-remote", 2, TRANSIENT);

    let prepared = prepare(&delivery, &shim, &[]);
    assert!(
        prepared.status.success(),
        "{}",
        String::from_utf8_lossy(&prepared.stderr)
    );
    assert_eq!(shim.count("ls-remote"), 3);

    shim.fail("ls-remote", 2, TRANSIENT);
    shim.fail("fetch", 2, TRANSIENT);
    let landed = land(&delivery, &shim, &[], &prepared.stdout);
    assert!(
        landed.status.success(),
        "{}",
        String::from_utf8_lossy(&landed.stderr)
    );
    assert!(shim.count("ls-remote") >= 3);
    assert!(shim.count("fetch") >= 3);
}

#[test]
fn deterministic() {
    let denied = tempfile::tempdir().expect("denied");
    let delivery = Native::governance(denied.path(), "R_kgDOUsHIOQ");
    let shim = Shim::new(denied.path());
    shim.fail("ls-remote", 3, DENIED);

    let output = prepare(&delivery, &shim, &[]);
    assert!(!output.status.success());
    assert_eq!(shim.count("ls-remote"), 1);

    let missing = tempfile::tempdir().expect("missing");
    let server = seat(missing.path());
    let shim = Shim::new(missing.path());
    shim.fail("fetch", 3, MISSING);

    let output = start(missing.path(), &server, &shim, &[]);
    assert!(!output.status.success());
    assert_eq!(shim.count("fetch"), 1);
}

#[test]
fn zero() {
    let flag = tempfile::tempdir().expect("cli zero");
    let delivery = Native::governance(flag.path(), "R_kgDOUsHIOQ");
    let shim = Shim::new(flag.path());
    shim.fail("ls-remote", 2, TRANSIENT);

    let output = prepare(&delivery, &shim, &["--github-retry", "0"]);
    assert!(!output.status.success());
    assert_eq!(shim.count("ls-remote"), 1);

    let file = tempfile::tempdir().expect("config zero");
    let server = seat(file.path());
    let shim = Shim::new(file.path());
    shim.fail("fetch", 2, TRANSIENT);
    let config = file.path().join("concord.toml");
    std::fs::write(
        &config,
        format!("home = {:?}\n[github]\nretry = 0\n", file.path()),
    )
    .expect("config");

    let output = start(
        file.path(),
        &server,
        &shim,
        &["--config", config.to_str().expect("config")],
    );
    assert!(!output.status.success());
    assert_eq!(shim.count("fetch"), 1);
}

#[test]
fn push() {
    let fixture = tempfile::tempdir().expect("push");
    let delivery = Native::governance(fixture.path(), "R_kgDOUsHIOQ");
    let shim = Shim::new(fixture.path());
    let prepared = prepare(&delivery, &shim, &[]);
    assert!(
        prepared.status.success(),
        "{}",
        String::from_utf8_lossy(&prepared.stderr)
    );

    shim.fail("ls-remote", 1, TRANSIENT);
    shim.fail("fetch", 1, TRANSIENT);
    shim.fail("push", 3, TRANSIENT);

    let output = land(&delivery, &shim, &["--github-retry", "3"], &prepared.stdout);
    refused(&output, "concord.delivery.provider");
    assert!(shim.count("ls-remote") >= 2);
    assert!(shim.count("fetch") >= 2);
    assert_eq!(shim.count("push"), 1);
}
