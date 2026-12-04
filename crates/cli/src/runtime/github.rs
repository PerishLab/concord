use runseal::github::{Cause, Client, Error, Outcome, Receipt};
use std::cell::Cell;
use std::net::SocketAddr;
use std::panic::Location;
use std::path::Path;
use std::time::Instant;

thread_local! {
    static RETRY: Cell<u8> = const { Cell::new(0) };
    static KIND: Cell<Kind> = const { Cell::new(Kind::Mutate) };
}

#[derive(Clone, Copy)]
enum Kind {
    Observe,
    Mutate,
}

pub(crate) fn install(retry: u8) {
    RETRY.with(|held| held.set(retry));
}

pub(crate) fn client(timeout: u64) -> Result<Client, String> {
    let held = match plumb::config::value("CONCORD_GITHUB_LOOPBACK") {
        Some(address) => {
            let address: SocketAddr = address.parse().map_err(|_| {
                "CONCORD_GITHUB_LOOPBACK must be an IP:PORT loopback address".to_string()
            })?;
            Client::loopback(&token()?, address)
        }
        None => match plumb::config::value("GITHUB_TOKEN_FILE") {
            Some(path) => Client::open(Path::new(&path)),
            None => Client::token(&token()?),
        },
    };
    held.map_err(describe)?.timeout(timeout).map_err(describe)
}

#[cfg(test)]
pub(crate) fn loopback(address: SocketAddr, timeout: u64) -> Result<Client, String> {
    Client::loopback("fixture_token", address)
        .map_err(describe)?
        .timeout(timeout)
        .map_err(describe)
}

#[track_caller]
pub(crate) fn observe<T>(
    operation: &str,
    run: impl Fn() -> Result<Receipt<T>, Error>,
) -> Result<Receipt<T>, Error> {
    KIND.with(|held| held.set(Kind::Observe));
    let site = Location::caller();
    let budget = RETRY.with(Cell::get);
    let mut used = 0;
    loop {
        match invoke(site, operation, &run) {
            Err(error) if used < budget && retryable(&error) => used += 1,
            result => return result,
        }
    }
}

#[track_caller]
pub(crate) fn call<T>(
    operation: &str,
    run: impl FnOnce() -> Result<Receipt<T>, Error>,
) -> Result<Receipt<T>, Error> {
    KIND.with(|held| held.set(Kind::Mutate));
    invoke(Location::caller(), operation, run)
}

fn invoke<T>(
    site: &'static Location<'static>,
    operation: &str,
    run: impl FnOnce() -> Result<Receipt<T>, Error>,
) -> Result<Receipt<T>, Error> {
    let place = format!("{}:{}", site.file(), site.line());
    let start = Instant::now();
    let reply = run();
    let outcome = match &reply {
        Ok(_) => "ok",
        Err(error) => match error.outcome {
            Outcome::Unsent => "unsent",
            Outcome::Refused => "refused",
            Outcome::Unknown => "unknown",
            _ => "error",
        },
    };
    crate::observation::call(operation, &place, start.elapsed(), outcome);
    reply
}

pub(crate) fn describe(error: Error) -> String {
    let kind = KIND.with(Cell::get);
    let text = format!(
        "{error}; HTTP status {:?}; request {:?}",
        error.evidence.status, error.evidence.request
    );
    if !retryable(&error) {
        return text;
    }
    match kind {
        Kind::Observe => {
            format!("{text}; opt-in read retry: --github-retry or [github] retry")
        }
        Kind::Mutate => {
            format!("{text}; observe the retained --plan; do not replay this write")
        }
    }
}

fn retryable(error: &Error) -> bool {
    error.cause == Cause::Network
        || (error.cause == Cause::Http && matches!(error.evidence.status, Some(502..=504)))
}

fn token() -> Result<String, String> {
    plumb::config::value("GH_TOKEN")
        .or_else(|| plumb::config::value("GITHUB_TOKEN"))
        .ok_or_else(|| "select a Runseal profile carrying a GitHub token".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use runseal::github::Evidence;
    use std::cell::Cell;

    fn network() -> Error {
        Error {
            outcome: Outcome::Unknown,
            cause: Cause::Network,
            evidence: Evidence::default(),
        }
    }

    fn ok() -> Receipt<()> {
        Receipt {
            outcome: Outcome::Observed,
            evidence: Evidence {
                attempts: 1,
                ..Evidence::default()
            },
            value: (),
        }
    }

    #[test]
    fn quiet() {
        install(0);
        let hits = Cell::new(0);
        let error = observe("issue.show", || {
            hits.set(hits.get() + 1);
            Err::<Receipt<()>, _>(network())
        })
        .expect_err("default");
        assert_eq!(hits.get(), 1);
        let text = describe(error);
        assert!(text.contains("--github-retry"), "{text}");
        assert!(text.contains("[github] retry"), "{text}");
    }

    #[test]
    fn recovers() {
        install(2);
        let hits = Cell::new(0);
        observe("issue.show", || {
            let next = hits.get() + 1;
            hits.set(next);
            if next < 3 { Err(network()) } else { Ok(ok()) }
        })
        .expect("retry");
        assert_eq!(hits.get(), 3);
    }

    #[test]
    fn spent() {
        install(1);
        let hits = Cell::new(0);
        let error = observe("issue.show", || {
            hits.set(hits.get() + 1);
            Err::<Receipt<()>, _>(network())
        })
        .expect_err("exhaust");
        assert_eq!(hits.get(), 2);
        assert!(describe(error).contains("--github-retry"));
    }

    #[test]
    fn writes() {
        install(5);
        let hits = Cell::new(0);
        let error = call("pull.squash", || {
            hits.set(hits.get() + 1);
            Err::<Receipt<()>, _>(network())
        })
        .expect_err("write");
        assert_eq!(hits.get(), 1);
        let text = describe(error);
        assert!(text.contains("--plan"), "{text}");
        assert!(!text.contains("--github-retry"), "{text}");
    }

    #[test]
    fn refused() {
        install(4);
        let hits = Cell::new(0);
        let error = observe("issue.show", || {
            hits.set(hits.get() + 1);
            Err::<Receipt<()>, _>(Error {
                outcome: Outcome::Refused,
                cause: Cause::Http,
                evidence: Evidence {
                    status: Some(401),
                    ..Evidence::default()
                },
            })
        })
        .expect_err("refused");
        assert_eq!(hits.get(), 1);
        let text = describe(error);
        assert!(!text.contains("--github-retry"), "{text}");
        assert!(!text.contains("--plan"), "{text}");
    }
}
