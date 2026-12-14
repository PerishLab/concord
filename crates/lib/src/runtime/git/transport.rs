use std::cell::Cell;
use std::time::Duration;

const DEFAULT: u8 = 2;
const DELAY: Duration = Duration::from_millis(250);

const DETERMINISTIC: &[&str] = &[
    "permission denied",
    "repository not found",
    "couldn't find remote ref",
    "authentication failed",
    "could not read username",
    "could not read password",
    "terminal prompts disabled",
    "host key verification failed",
    "not a git repository",
    "bad object",
    "corrupt",
    "returned error: 400",
    "returned error: 401",
    "returned error: 403",
    "returned error: 404",
];

const TRANSIENT: &[&str] = &[
    "kex_exchange_identification",
    "connection reset by peer",
    "connection was reset",
    "unexpected eof",
    "early eof",
    "the remote end hung up unexpectedly",
    "connection timed out",
    "operation timed out",
    "temporary failure in name resolution",
    "connection closed by",
    "broken pipe",
    "rpc failed; curl",
    "rpc failed; http 502",
    "rpc failed; http 503",
    "rpc failed; http 504",
    "returned error: 502",
    "returned error: 503",
    "returned error: 504",
    "502 bad gateway",
    "503 service unavailable",
    "504 gateway timeout",
];

thread_local! {
    static RETRY: Cell<Option<u8>> = const { Cell::new(None) };
}

pub fn install(retry: Option<u8>) {
    RETRY.with(|held| held.set(retry));
}

pub fn budget() -> u8 {
    RETRY.with(Cell::get).unwrap_or(DEFAULT)
}

pub fn delay(attempt: u8) -> Duration {
    DELAY.saturating_mul(u32::from(attempt.max(1)))
}

pub fn idempotent(args: &[&str]) -> bool {
    matches!(args.first(), Some(&"fetch" | &"ls-remote"))
}

pub fn transient(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    if DETERMINISTIC.iter().any(|marker| lower.contains(marker)) {
        return false;
    }
    TRANSIENT.iter().any(|marker| lower.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        for message in [
            "kex_exchange_identification: read: Connection reset by peer\nfatal: Could not read from remote repository.",
            "ssh: connect to host github.com port 22: Connection timed out",
            "ssh: Could not resolve hostname github.com: Temporary failure in name resolution",
            "error: RPC failed; curl 56 Recv failure: Connection reset by peer\nfatal: the remote end hung up unexpectedly",
            "fatal: early EOF\nfatal: fetch-pack: invalid index-pack output",
            "fatal: unexpected EOF",
            "fatal: unable to access 'https://github.com/PerishLab/concord.git/': The requested URL returned error: 502",
            "fatal: unable to access 'https://github.com/PerishLab/concord.git/': The requested URL returned error: 503",
            "fatal: unable to access 'https://github.com/PerishLab/concord.git/': The requested URL returned error: 504",
            "error: RPC failed; HTTP 503 curl 22 The requested URL returned error: 503",
        ] {
            assert!(transient(message), "expected transient: {message}");
        }
    }

    #[test]
    fn rejects() {
        for message in [
            "git@github.com: Permission denied (publickey).\nfatal: Could not read from remote repository.",
            "ERROR: Repository not found.\nfatal: Could not read from remote repository.",
            "fatal: couldn't find remote ref main",
            "fatal: Authentication failed for 'https://github.com/PerishLab/concord.git/'",
            "fatal: could not read Username for 'https://github.com': terminal prompts disabled",
            "Host key verification failed.\nfatal: Could not read from remote repository.",
            "fatal: not a git repository (or any of the parent directories): .git",
            "error: object file .git/objects/ab/cd is corrupt",
            "fatal: unable to access 'https://github.com/PerishLab/concord.git/': The requested URL returned error: 403",
            "fatal: unable to access 'https://github.com/PerishLab/concord.git/': The requested URL returned error: 404",
        ] {
            assert!(!transient(message), "expected deterministic: {message}");
        }
    }

    #[test]
    fn guards() {
        assert!(idempotent(&["fetch", "--prune", "origin"]));
        assert!(idempotent(&["ls-remote", "--heads", "origin"]));
        assert!(!idempotent(&["push", "origin", "HEAD:refs/heads/main"]));
        assert!(!idempotent(&["update-ref", "-d", "refs/remotes/origin/x"]));
        assert!(!idempotent(&[]));
    }

    #[test]
    fn respects() {
        install(None);
        assert_eq!(budget(), 2);
        install(Some(0));
        assert_eq!(budget(), 0);
        install(Some(4));
        assert_eq!(budget(), 4);
        install(None);
    }
}
