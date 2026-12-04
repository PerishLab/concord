pub(super) mod survey;

use super::{
    fault, inspect, issue,
    target::Target,
    wire::{self, Client},
};
use crate::grammar::project::Observe;
use concord_core::Result;
use runseal::github::board::{Detail, Section};
use serde_json::{Value, json};

pub(super) async fn run(args: Observe, output: bool) -> Result<()> {
    let Observe {
        project,
        size,
        pages,
        timeout,
    } = args;
    let target = Target::parse(&project)?;
    let client = Client::new(timeout);
    let started = super::now();
    let project = &client.project(&target).await?;
    let mut collections = serde_json::Map::new();
    let mut diagnostics = Vec::new();
    for (name, section) in [
        ("fields", Section::Fields),
        ("items", Section::Items(Detail::Observe)),
        ("views", Section::Views),
        ("workflows", Section::Workflows),
        ("repositories", Section::Repositories),
        ("statusUpdates", Section::Updates),
    ] {
        let bound = if name == "items" { size.min(20) } else { size };
        let mut collection = wire::collect(&client, project, section, (bound, pages)).await?;
        match name {
            "fields" => inspect::fields(&mut collection.nodes, project)?,
            "items" => inspect::items(&mut collection.nodes, project)?,
            "views" | "workflows" => inspect::configuration(&collection.nodes, project, name)?,
            _ => {}
        }
        if !collection.complete {
            diagnostics.push(json!({"code": "page-budget", "connection": name}));
        }
        collections.insert(name.into(), collection.value());
    }
    let mut collections = Value::Object(collections);
    issue::observe(&client, &mut collections, pages).await?;
    let finality = client
        .metadata(project["id"].as_str().expect("qualified Project"))
        .await?;
    if finality != *project {
        return Err(fault(
            "changed",
            "Project metadata changed or became inaccessible before observation completed",
        ));
    }
    inspect::gaps(&collections, "collections", &mut diagnostics)?;
    inspect::diagnose(
        collections["items"]["nodes"]
            .as_array()
            .expect("collected items"),
        &mut diagnostics,
    );
    crate::dispatch::emit(
        json!({"project": {
            "schema": "concord.project-observation/v1",
            "identity": project,
            "collections": collections,
            "complete": diagnostics.is_empty(),
            "diagnostics": diagnostics,
            "started_at": started,
            "observed_at": super::now(),
            "consistency": "live interval; Project metadata checked on every page and at completion; Issue facts can change independently; no atomic snapshot",
            "order": "items connection order is native Project item order; view sort is separately reported",
            "unknown": [
                "GraphQL view fields omit some native built-in fields, including Type; omission is not absence; visibleFields totalCount is not requested because its native resolver fails; its pageInfo remains authoritative",
                "workflow identity, name and enabled state are observable; trigger/action details and external automation are not exposed by this API",
                "Project membership is not delegation; viewerCanUpdate is provider capability only",
                "attached Issue values are read separately through the native Issue field endpoint; item.fieldValues omission is not an unset value"
            ],
            "semantics": "read-only observation; Issue body/comments own acceptance; no ranking inference, local planning replica or write authorization"
        }}),
        output,
    )
}
