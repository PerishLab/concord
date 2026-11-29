use super::*;

#[test]
fn snapshot() {
    let fixture = tempfile::tempdir().expect("fixture");
    bootstrap(fixture.path());
    let version = plumb::version!("CONCORD");
    let session = "abcd-internal-session-wxyz";
    let prose = "Snapshot.";
    let body = format!(
        "{prose}\n\n<p align=\"right\"><sub><a href=\"https://github.com/PerishLab/concord\">Concord</a> {version} · Codex v0.170.0 · gpt-6.2-sol · personal/perish · abcd…wxyz</sub></p>\n\n<!-- concord.issue-comment/v2\n{{\"concord_version\":\"{version}\",\"agent\":\"codex\",\"runtime_version\":\"v0.170.0\",\"model\":\"gpt-6.2-sol\",\"host\":\"personal/perish\",\"session\":\"abcd…wxyz\",\"summary\":\"Concord {version} · Codex v0.170.0 · gpt-6.2-sol · personal/perish · abcd…wxyz\"}}\n-->"
    );
    let mock = provider("OPEN", &body, Answer::Exact);
    let output = execute(
        fixture.path(),
        Run {
            server: &mock.server,
            body: prose,
            environment: &[
                ("CODEX_THREAD_ID", session),
                ("CONCORD_HOST_ID", "personal/perish"),
                ("CONCORD_AGENT_RUNTIME_VERSION", "v0.170.0"),
                ("CONCORD_AGENT_MODEL", "gpt-6.2-sol"),
            ],
            timeout: 10,
        },
        false,
    );
    assert!(output.status.success(), "{:?}", output.stderr);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("GitHub comment accepted · https://github.com/"));
    assert!(stdout.contains(&format!(
        "\nConcord {version} · Codex v0.170.0 · gpt-6.2-sol · personal/perish · abcd…wxyz\n"
    )));
    assert!(!stdout.contains(session));
    request(&mock, &body);
}
