use super::comment::Execution;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    #[serde(rename = "concord_version")]
    version: String,
    agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "runtime_version")]
    runtime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    session: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "format")]
pub enum Origin {
    #[serde(rename = "v1")]
    Legacy {
        #[serde(flatten)]
        execution: Execution,
    },
    #[serde(rename = "v2")]
    Signed {
        #[serde(flatten)]
        signature: Signature,
        summary: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decoded {
    #[serde(flatten)]
    signature: Signature,
    summary: String,
}

impl Signature {
    pub(crate) fn capture(execution: &Execution) -> Self {
        let (runtime, model) = concord_core::runtime();
        Self {
            version: plumb::version!("CONCORD").to_string(),
            agent: execution.agent.clone(),
            runtime: runtime.filter(|value| token(value)),
            model: model.filter(|value| token(value)),
            host: execution.host.clone(),
            session: abbreviate(&execution.session),
        }
    }

    pub(super) fn agrees(&self, execution: &Execution) -> bool {
        self.names(execution) && self.values() && self.session == abbreviate(&execution.session)
    }

    fn names(&self, execution: &Execution) -> bool {
        self.agent == execution.agent && label(&self.agent).is_some() && self.host == execution.host
    }

    fn values(&self) -> bool {
        self.versions()
            && self.model.as_deref().is_none_or(token)
            && self.host.as_deref().is_none_or(host)
    }

    fn versions(&self) -> bool {
        token(&self.version) && self.runtime.as_deref().is_none_or(token)
    }

    pub(super) fn html(&self) -> String {
        format!(
            "<p align=\"right\"><sub><a href=\"https://github.com/PerishLab/concord\">Concord</a> {}</sub></p>",
            self.details()
        )
    }

    pub(super) fn marker(&self) -> serde_json::Result<String> {
        #[derive(Serialize)]
        struct Marker<'a> {
            #[serde(flatten)]
            signature: &'a Signature,
            summary: String,
        }
        serde_json::to_string(&Marker {
            signature: self,
            summary: self.text(),
        })
    }

    pub(crate) fn text(&self) -> String {
        format!("Concord {}", self.details())
    }

    fn details(&self) -> String {
        let mut agent = label(&self.agent).expect("validated agent").to_string();
        if let Some(version) = &self.runtime {
            agent.push(' ');
            agent.push_str(version);
        }
        [
            Some(self.version.as_str()),
            Some(agent.as_str()),
            self.model.as_deref(),
            self.host.as_deref(),
            self.session.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
    }
}

pub(super) fn parse(body: &str) -> Option<Origin> {
    let content = body.trim_end().strip_suffix("\n-->")?;
    let (_, rest) = content.rsplit_once("<!-- concord.issue-comment/")?;
    let (format, raw) = rest.split_once('\n')?;
    match format {
        "v2" => signed(raw),
        "v1" => legacy(raw),
        _ => None,
    }
}

fn signed(raw: &str) -> Option<Origin> {
    let decoded: Decoded = serde_json::from_str(raw).ok()?;
    let known = label(&decoded.signature.agent).is_some();
    let valid = known && decoded.signature.values() && decoded.summary == decoded.signature.text();
    valid.then_some(Origin::Signed {
        signature: decoded.signature,
        summary: decoded.summary,
    })
}

fn legacy(raw: &str) -> Option<Origin> {
    let execution: Execution = serde_json::from_str(raw).ok()?;
    let valid = !execution.agent.trim().is_empty()
        && !execution.session.trim().is_empty()
        && execution.host.as_deref().is_none_or(host);
    valid.then_some(Origin::Legacy { execution })
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.+:/".contains(&byte))
}

fn host(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/".contains(&byte))
}

fn abbreviate(session: &str) -> Option<String> {
    if session.len() < 12
        || !session
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/ ".contains(&byte))
    {
        return None;
    }
    Some(format!(
        "{}…{}",
        &session[..4],
        &session[session.len() - 4..]
    ))
}

pub(super) fn label(agent: &str) -> Option<&'static str> {
    match agent {
        "grok-bot" => Some("Grok Bot"),
        "agy" => Some("Agy"),
        "claude" => Some("Claude"),
        "codex" => Some("Codex"),
        "grok" => Some("Grok"),
        "santi" => Some("Santi"),
        _ => None,
    }
}
