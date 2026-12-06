use super::signature;
pub use super::signature::Signature;

use concord_core::activity::Operator;
use concord_core::{Coordinate, Error, Result};
use runseal::github::Comment;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::Read;
use std::path::{Path, PathBuf};

const BODY: usize = 65_536;
const SEMANTICS: &str =
    "execution fields are caller-environment observations, not identity or authority";

pub enum Source<'a> {
    File(&'a Path),
    Inline(&'a str),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Execution {
    pub agent: String,
    pub session: String,
    pub host: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Declared {
    pub node: String,
    pub url: String,
    pub created: String,
    pub issue: String,
    pub execution: Execution,
    #[serde(skip)]
    pub signature: Signature,
    pub semantics: String,
}

pub async fn declare(
    coordinate: &Coordinate,
    source: Source<'_>,
    timeout: u64,
) -> Result<Declared> {
    let text = match source {
        Source::File(path) => read(path)?,
        Source::Inline(body) => inline(body)?,
    };
    let execution = execution()?;
    let signature = Signature::capture(&execution);
    let body = render(&text, &execution, Some(&signature))?;
    let issue = super::observe::issue(coordinate, timeout).await?;
    let reply = submit(&issue.node, &body, timeout).await?;
    verify(coordinate, &body, &reply)?;
    Ok(Declared {
        node: reply.id,
        url: reply.url,
        created: reply.created,
        issue: coordinate.identity(),
        execution,
        signature,
        semantics: SEMANTICS.to_string(),
    })
}

pub fn output(comment: Declared, json: bool) -> Result<()> {
    if json {
        return super::super::super::emit(json!({"comment": comment}), true);
    }
    if crate::output::line(format_args!("GitHub comment accepted · {}", comment.url)) {
        let _ = crate::output::line(comment.signature.text());
    }
    Ok(())
}

pub(in crate::dispatch) fn execution() -> Result<Execution> {
    let operator = Operator::detect().ok_or_else(|| {
        Error::typed(
            "concord.issue.comment.operator",
            "Issue comment declaration requires exactly one valid agent session",
        )
    })?;
    Ok(Execution {
        agent: operator.agent.name().to_string(),
        session: operator.session,
        host: concord_core::host()?,
    })
}

pub(in crate::dispatch) fn render(
    prose: &str,
    execution: &Execution,
    signature: Option<&Signature>,
) -> Result<String> {
    let prose = prose.trim_end();
    if prose.trim().is_empty() {
        return Err(Error::typed(
            "concord.issue.comment.empty",
            "Issue comment body must not be empty",
        ));
    }
    let (style, card, marker) = match signature {
        Some(signature) => {
            if !signature.agrees(execution) {
                return Err(Error::typed(
                    "concord.issue.comment.signature",
                    "execution signature disagrees with its recorded execution or public shape",
                ));
            }
            ("v2", signature.html(), signature.marker())
        }
        None => ("v1", legacy(execution), serde_json::to_string(execution)),
    };
    let marker =
        marker.map_err(|error| Error::typed("concord.issue.comment.encode", error.to_string()))?;
    let body = format!("{prose}\n\n{card}\n\n<!-- concord.issue-comment/{style}\n{marker}\n-->");
    if body.len() > BODY {
        return Err(Error::typed(
            "concord.issue.comment.limit",
            format!("rendered Issue comment exceeds {BODY} bytes"),
        ));
    }
    Ok(body)
}

fn legacy(execution: &Execution) -> String {
    let session = &execution.session;
    let host = execution
        .host
        .as_ref()
        .map(|host| format!(" · host `{host}`"))
        .unwrap_or_default();
    let title = match execution.agent.as_str() {
        "grok-bot" => format!("**🫧 {session}** · Grok Bot"),
        agent => signature::label(agent)
            .map_or_else(|| format!("**`{agent}`**"), |label| format!("**{label}**")),
    };
    format!("> {title}\n> concord session `{session}`{host}")
}

fn inline(body: &str) -> Result<String> {
    if body.len() > BODY {
        return Err(Error::typed(
            "concord.issue.comment.limit",
            format!("Issue comment input exceeds {BODY} bytes"),
        ));
    }
    prose(body.to_string())
}

fn read(path: &Path) -> Result<String> {
    let bytes = if path == Path::new("-") {
        bounded(std::io::stdin().lock(), "stdin")?
    } else {
        regular(path)?
    };
    let body = String::from_utf8(bytes).map_err(|error| {
        Error::typed(
            "concord.issue.comment.encoding",
            format!("Issue comment input must be UTF-8: {error}"),
        )
    })?;
    prose(body)
}

fn prose(body: String) -> Result<String> {
    if serde_json::from_str::<serde::de::IgnoredAny>(&body).is_ok() {
        return Err(Error::typed(
            "concord.issue.comment.json",
            "Issue comment input is Markdown prose, not a bare JSON document; use prose or fenced JSON",
        ));
    }
    Ok(body)
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| {
        Error::typed(
            "concord.issue.comment.read",
            format!("cannot inspect input {}: {error}", path.display()),
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(Error::typed(
            "concord.issue.comment.type",
            format!("input is not a regular file: {}", path.display()),
        ));
    }
    let file = std::fs::File::open(PathBuf::from(path)).map_err(|error| {
        Error::typed(
            "concord.issue.comment.read",
            format!("cannot open input {}: {error}", path.display()),
        )
    })?;
    bounded(file, &path.display().to_string())
}

fn bounded(mut reader: impl Read, label: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take((BODY + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| {
            Error::typed(
                "concord.issue.comment.read",
                format!("cannot read {label}: {error}"),
            )
        })?;
    if bytes.len() > BODY {
        return Err(Error::typed(
            "concord.issue.comment.limit",
            format!("Issue comment input exceeds {BODY} bytes"),
        ));
    }
    Ok(bytes)
}

pub(in crate::dispatch) async fn submit(
    subject: &str,
    body: &str,
    timeout: u64,
) -> Result<Comment> {
    super::native::comment(subject, body, timeout)
}

pub(in crate::dispatch) fn verify(
    coordinate: &Coordinate,
    body: &str,
    reply: &Comment,
) -> Result<()> {
    let prefix = format!(
        "https://github.com/{}/{}/issues/{}#issuecomment-",
        coordinate.owner, coordinate.repository, coordinate.number
    );
    let identity = !reply.id.trim().is_empty() && !reply.created.trim().is_empty();
    let content = reply.url.starts_with(&prefix) && reply.body == body;
    if !identity || !content {
        return Err(disagreement(
            "GitHub comment reply disagrees with the requested Issue or rendered body",
        ));
    }
    Ok(())
}

fn disagreement(message: impl Into<String>) -> Error {
    Error::typed(
        "concord.issue.comment.disagreement",
        format!(
            "{}; completion is unknown; observe the exact Issue before another write",
            message.into()
        ),
    )
}
