use concord_core::acceptance::{
    Judgment, Marker, Reference, Release, Target, Verification, digest,
};
use concord_core::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};

const SHAPE: &str = r#"{"prose":"Reviewed merged source or complete stable release evidence","judgment":"satisfied","verification":"manual","evidence":["PR merged at <sha>"],"remaining":[],"release":null}"#;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    pub prose: String,
    pub judgment: Judgment,
    pub verification: Verification,
    pub evidence: Vec<String>,
    #[serde(default)]
    pub remaining: Vec<String>,
    #[serde(default)]
    pub release: Option<Release>,
}

impl Input {
    pub fn read(path: &Path) -> Result<Self> {
        let input: Self = crate::dispatch::input::read(path, SHAPE)?;
        if input.prose.trim().is_empty() {
            return Err(Error::typed(
                "concord.acceptance.prose",
                "settle requires explicit nonempty reviewer prose",
            ));
        }
        if input.judgment != Judgment::Satisfied {
            return Err(Error::typed(
                "concord.settle.judgment",
                "settle requires a satisfied closure judgment; use concord acceptance judge and apply for unmet reviews",
            ));
        }
        if input.evidence.is_empty() || !input.remaining.is_empty() {
            return Err(Error::typed(
                "concord.acceptance.protocol",
                "satisfied closure requires evidence and no remaining obligations",
            ));
        }
        Ok(input)
    }

    pub fn marker(&self, target: Target, declaration: Reference, body: &str) -> Result<Marker> {
        let marker = Marker::Closure {
            target,
            declaration,
            judgment: self.judgment,
            verification: self.verification,
            review: digest(body),
            evidence: self.evidence.clone(),
            remaining: self.remaining.clone(),
            release: self.release.clone(),
        };
        marker.render()?;
        Ok(marker)
    }
}

#[derive(Default)]
pub(super) struct Retained {
    pub path: Option<PathBuf>,
    pub plan: Option<Value>,
}

pub(super) struct Recovery {
    pub stage: &'static str,
    pub command: String,
    pub path: Option<PathBuf>,
    pub plan: Option<Value>,
}

pub(super) fn preflight(directory: Option<&Path>) -> Result<()> {
    if let Some(directory) = directory {
        inspect(directory, true)?;
    }
    Ok(())
}

fn inspect(directory: &Path, allow_missing: bool) -> Result<()> {
    if directory.as_os_str().is_empty() {
        return Err(destination(directory, "path must not be empty"));
    }
    let absolute = std::path::absolute(directory).map_err(|error| destination(directory, error))?;
    let mut component = PathBuf::new();
    for part in absolute.components() {
        component.push(part);
        if !component.has_root() {
            continue;
        }
        match std::fs::symlink_metadata(&component) {
            Ok(meta) if meta.is_dir() && !meta.is_symlink() => {}
            Ok(_) => {
                return Err(destination(
                    directory,
                    format!("{} must be a real directory", component.display()),
                ));
            }
            Err(error)
                if allow_missing
                    && error.kind() == std::io::ErrorKind::NotFound
                    && component.parent().is_some() => {}
            Err(error) => return Err(destination(directory, error)),
        }
    }
    for name in ["acceptance-plan.json", "close-plan.json"] {
        let path = directory.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() && !meta.is_symlink() => {}
            Ok(_) => return Err(destination(&path, "expected a regular plan file")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(destination(&path, error)),
        }
    }
    Ok(())
}

fn destination(path: &Path, error: impl std::fmt::Display) -> Error {
    Error::typed(
        "concord.settle.plan_dir",
        format!("--plan-dir {}: {error}", path.display()),
    )
}

pub(super) fn persist(
    directory: Option<&Path>,
    name: &str,
    value: &Value,
) -> Result<Option<PathBuf>> {
    let Some(directory) = directory else {
        return Ok(None);
    };
    inspect(directory, true)?;
    std::fs::create_dir_all(directory).map_err(|error| destination(directory, error))?;
    inspect(directory, false)?;
    let path = directory.join(name);
    let bytes = serde_json::to_vec_pretty(value).map_err(|error| destination(&path, error))?;
    let temporary = directory.join(format!(".{name}.{}.tmp", std::process::id()));
    let mut file =
        std::fs::File::create_new(&temporary).map_err(|error| destination(&temporary, error))?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, &path)
    })();
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temporary);
        return Err(destination(&path, error));
    }
    Ok(Some(path))
}

pub(super) fn drift(
    message: impl Into<String>,
    recovery: &str,
    retained: Option<&Retained>,
) -> Error {
    stopped(
        Error::typed("concord.settle.drift", message),
        recovery,
        retained,
    )
}

pub(super) fn stopped(error: Error, recovery: &str, retained: Option<&Retained>) -> Error {
    let path = retained
        .and_then(|held| held.path.as_ref())
        .map(|file| file.display().to_string());
    let plan = retained.and_then(|held| held.plan.clone());
    let location = path
        .as_deref()
        .map(|file| format!("; retained plan at {file}"))
        .unwrap_or_default();
    Error::detailed(
        error.code(),
        format!(
            "{}{location}; stop without replay and inspect with: {recovery}",
            error.message()
        ),
        json!({
            "outcome": "not-attempted",
            "attempted": false,
            "recovery": recovery,
            "plan_path": path,
            "plan": plan,
            "cause": error.details(),
        }),
    )
}

pub(super) fn uncertain(code: &str, error: Error, recovery: Recovery) -> Error {
    let path = recovery
        .path
        .as_ref()
        .map(|file| file.display().to_string());
    let location = path
        .as_deref()
        .map(|file| format!("; retained plan at {file}"))
        .unwrap_or_default();
    let mut details = json!({
        "outcome": "unknown",
        "attempted": true,
        "stage": recovery.stage,
        "cause_code": error.code(),
        "recovery": recovery.command,
        "plan_path": path,
        "plan": recovery.plan,
        "semantics": super::SEMANTICS,
    });
    if error.code() == "concord.issue.close.acceptance" {
        details["cause"] = json!(error.details());
    }
    Error::detailed(
        code,
        format!(
            "{}{location}; stop without replay and inspect with: {}",
            error.message(),
            recovery.command
        ),
        details,
    )
}

pub(super) fn amended(error: Error, show: String) -> Error {
    if error.code() == "concord.settle.indeterminate" {
        return uncertain(
            "concord.settle.indeterminate",
            error,
            Recovery {
                stage: "checklist",
                command: show,
                path: None,
                plan: None,
            },
        );
    }
    error
}

pub(super) fn judged(error: Error, show: String, path: Option<PathBuf>, plan: Value) -> Error {
    if error.code() == "concord.settle.indeterminate" {
        return uncertain(
            "concord.settle.indeterminate",
            error,
            Recovery {
                stage: "acceptance",
                command: show,
                path,
                plan: Some(plan),
            },
        );
    }
    let retained = Retained {
        path,
        plan: Some(plan),
    };
    stopped(error, &show, Some(&retained))
}

pub(super) fn command(issue: &str, path: Option<&Path>) -> String {
    match path {
        Some(file) => format!(
            "concord issue close recover {issue} --input {}",
            file.display()
        ),
        None => format!("concord issue close recover {issue} --input -"),
    }
}
