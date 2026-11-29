use serde_json::json;

pub(super) fn body(prose: &str, agent: &str, session: &str, host: Option<&str>) -> String {
    let session = (session.len() >= 12)
        .then(|| format!("{}…{}", &session[..4], &session[session.len() - 4..]));
    let version = plumb::version!("CONCORD");
    let mut execution = json!({"concord_version": version, "agent": agent});
    let name = match agent {
        "grok-bot" => "Grok Bot",
        "agy" => "Agy",
        "claude" => "Claude",
        "codex" => "Codex",
        "grok" => "Grok",
        "santi" => "Santi",
        _ => unreachable!(),
    };
    let mut marker = format!(
        "{{\"concord_version\":{},\"agent\":{}",
        execution["concord_version"], execution["agent"]
    );
    let mut details = format!("{version} · {name}");
    for (key, value) in [("host", host), ("session", session.as_deref())] {
        if let Some(value) = value {
            execution[key] = value.into();
            marker.push_str(&format!(",\"{key}\":{}", execution[key]));
            details.push_str(&format!(" · {value}"));
        }
    }
    marker.push_str(&format!(
        ",\"summary\":{}}}",
        json!(format!("Concord {details}"))
    ));
    format!(
        "{prose}\n\n<p align=\"right\"><sub><a href=\"https://github.com/PerishLab/concord\">Concord</a> {details}</sub></p>\n\n<!-- concord.issue-comment/v2\n{marker}\n-->"
    )
}
