use super::*;

pub(super) fn invoke(space: &Path, run: Run<'_>) -> Output {
    execute(space, run, true)
}

pub(super) fn execute(space: &Path, run: Run<'_>, json: bool) -> Output {
    let timeout = run.timeout.to_string();
    let mut process = spawn::concord(space);
    run.server.attach(&mut process);
    process.args(["--home", space.to_str().expect("root")]);
    if json {
        process.arg("--json");
    }
    process
        .args([
            "issue",
            "comment",
            "PerishLab/concord#83",
            "--observe-timeout",
            &timeout,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in run.environment {
        process.env(name, value);
    }
    let mut child = process.spawn().expect("spawn Concord");
    child
        .stdin
        .as_mut()
        .expect("Concord stdin")
        .write_all(run.body.as_bytes())
        .expect("write body");
    child.wait_with_output().expect("wait for Concord")
}
