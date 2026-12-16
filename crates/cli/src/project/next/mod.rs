mod choice;
mod explain;
mod read;
pub(in crate::project) mod scope;
#[cfg(test)]
mod tests;

use super::{fault, wire::Client};
use crate::grammar::project::Next;
use concord_core::Result;
use serde_json::{Value, json};

pub(super) async fn run(
    args: Next,
    output: bool,
    phase: Option<&crate::phase::Binding>,
) -> Result<()> {
    let Next {
        observe: args,
        explain,
    } = args;
    let client = Client::new(args.timeout);
    let started = super::now();
    let state = read::state(&client, &args).await?;
    let day = i64::try_from((started + 8 * 3600) / 86400).map_err(|_| {
        fault(
            "date",
            "current calendar day is outside the supported range",
        )
    })?;
    let mut result = select(&state, day, explain)?;
    if !result["issue"].is_null() {
        read::confirm(&client, &result["issue"]).await?;
        let issue = &result["issue"];
        let target = format!(
            "{}#{}",
            issue["repository"]["nameWithOwner"]
                .as_str()
                .unwrap_or_default(),
            issue["number"]
        );
        result["phase"] = crate::phase::observe(
            phase,
            &target,
            issue["id"].as_str().expect("native Issue"),
            args.timeout,
        )
        .await;
        read::confirm(&client, &result["issue"]).await?;
    }
    read::finish(&client, &state["project"]).await?;
    let finished = super::now();
    if (started + 8 * 3600) / 86400 != (finished + 8 * 3600) / 86400 {
        return Err(fault(
            "changed",
            "local calendar day changed during selection; read again",
        ));
    }
    result["schema"] = json!("concord.project-next/v1");
    result["project"] = json!({"id":state["project"]["id"],"url":state["project"]["url"],"title":state["project"]["title"],"updatedAt":state["project"]["updatedAt"]});
    result["started_at"] = json!(started);
    result["observed_at"] = json!(finished);
    result["timezone"] = json!("Asia/Shanghai");
    result["semantics"] = json!(
        "live planning observation, not execution readiness, ownership or permission; local Members/Claims/activity are not observed; use Issue preflight before acting"
    );
    if output {
        crate::output::value(json!({"next":result,"version":1}), true);
    } else if explain {
        explain::print(&result);
    } else if let Some(url) = result["issue"]["url"].as_str()
        && crate::output::line(format_args!(
            "{url}\n{}\n{}",
            result["issue"]["title"].as_str().unwrap_or(""),
            result["reason"].as_str().unwrap_or("")
        ))
    {
        let _ = crate::output::line(format_args!("Phase: {}", result["phase"]));
    }
    Ok(())
}

fn select(state: &Value, day: i64, explain: bool) -> Result<Value> {
    let mut trace = explain.then(|| explain::Trace::new(state));
    if state["project"]["closed"] == true {
        let mut result = empty("Project is closed");
        result["availability"] = json!("closed");
        return Ok(explain::finish(trace, result));
    }
    let (scope, availability) = scope::Scope::inspect(&state["fields"], day)?;
    let Some(scope) = scope else {
        let mut result = empty("planning fields or current cycle are missing or ambiguous");
        result["availability"] = json!(availability);
        return Ok(explain::finish(trace, result));
    };
    let item = choice::select(
        &state["items"],
        &scope,
        &state["project"],
        |item, reason| {
            if let Some(trace) = &mut trace {
                trace.skip(item, reason);
            }
        },
    )?;
    let mut result = json!({"issue":null,"item":null,"priority":null,"cycle":scope.period,"fields":{"cycle":scope.cycle,"priority":scope.priority},"availability":"ready","reason":"no eligible ordinary open Issue in the current cycle"});
    if let Some(item) = item {
        result["item"] = item["id"].clone();
        result["issue"] = item["content"].clone();
        result["priority"] = scope.priority(item)?;
        result["reason"] = json!(
            "first eligible ordinary open Issue in current-cycle native item order; priority is reported without reranking"
        );
    }
    Ok(explain::finish(trace, result))
}

fn empty(reason: &str) -> Value {
    json!({"issue":null,"item":null,"priority":null,"cycle":null,"fields":null,"reason":reason})
}
