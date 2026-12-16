use serde_json::{Value, json};
use std::collections::HashSet;

pub(super) struct Trace<'a> {
    ids: HashSet<&'a str>,
    known: bool,
    visible: usize,
    skipped: Vec<Value>,
}

impl<'a> Trace<'a> {
    pub(super) fn new(state: &'a Value) -> Self {
        let items = state["items"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut ids = HashSet::new();
        let mut known = true;
        for item in items {
            let content = &item["content"];
            match content["__typename"].as_str() {
                Some("Issue") => {
                    if let Some(id) = content["id"].as_str().filter(|id| !id.is_empty()) {
                        ids.insert(id);
                    } else {
                        known = false;
                    }
                }
                Some("PullRequest" | "DraftIssue") => {}
                _ => known = false,
            }
        }
        Self {
            ids,
            known,
            visible: items.len(),
            skipped: Vec::new(),
        }
    }

    fn location(&self, blocker: &Value) -> &'static str {
        match blocker["id"].as_str().filter(|id| !id.is_empty()) {
            Some(id) if self.ids.contains(id) => "inside-project",
            Some(_) if self.known => "outside-project",
            _ => "unknown",
        }
    }

    pub(super) fn skip(&mut self, item: &Value, reason: &str) {
        let issue = &item["content"];
        let mut reasons = vec![reason];
        let mut blockers = Vec::new();
        if matches!(reason, "needs-label" | "open-native-blockers") {
            blockers = issue["blockedBy"]["nodes"].as_array().into_iter().flatten()
                .filter(|blocker| blocker["state"] == "OPEN")
                .map(|blocker| json!({"id":blocker["id"],"url":blocker["url"],"scope":self.location(blocker)}))
                .collect();
            if reason == "needs-label" && !blockers.is_empty() {
                reasons.push("open-native-blockers");
            }
        }
        self.skipped.push(
            json!({"item":item["id"],"url":issue["url"],"reasons":reasons,"blockers":blockers}),
        );
    }
}

pub(super) fn finish(trace: Option<Trace<'_>>, mut result: Value) -> Value {
    if let Some(trace) = trace {
        let availability = result["availability"].clone();
        let outcome = match availability.as_str() {
            Some("no-current-cycle") => "no-active-cycle",
            Some("missing-fields") => "missing-planning-fields",
            Some("ready") if !result["issue"].is_null() => "selected",
            Some("ready") if trace.known => "no-eligible-work",
            Some("ready") | None => "unknown",
            Some(other) => other,
        };
        if outcome == "unknown" {
            result["reason"] = json!("Project membership is only partially visible");
        }
        result["explanation"] = json!({"outcome":outcome,"scope":{"visible_items":trace.visible,"membership_known":trace.known,"truncated":false},"skipped":trace.skipped});
    }
    result
}

pub(super) fn print(result: &Value) {
    let report = &result["explanation"];
    let _ = crate::output::line(format_args!(
        "{}  {}  observed_at={}  scope={}\n{}",
        result["project"]["url"].as_str().unwrap_or_default(),
        report["outcome"].as_str().unwrap_or_default(),
        result["observed_at"],
        report["scope"],
        result["reason"].as_str().unwrap_or_default()
    ));
    for item in report["skipped"].as_array().into_iter().flatten() {
        let _ = crate::output::line(format_args!(
            "Skipped {}  {}",
            item["url"].as_str().unwrap_or("unknown"),
            item["reasons"]
        ));
        for blocker in item["blockers"].as_array().into_iter().flatten() {
            let _ = crate::output::line(format_args!(
                "  Blocked by {} ({})",
                blocker["url"].as_str().unwrap_or("unknown"),
                blocker["scope"].as_str().unwrap_or_default()
            ));
        }
    }
    if let Some(url) = result["issue"]["url"].as_str() {
        let _ = crate::output::line(format_args!("Next {url}"));
    }
}
