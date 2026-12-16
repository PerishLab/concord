#[cfg(any(windows, test))]
use crate::Error;
use crate::Result;
#[cfg(windows)]
use crate::config;
use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};

pub(super) fn preflight(worktree: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        let current = config::directory().map_err(|error| {
            Error::typed(
                "concord.member.cwd",
                format!("Cannot inspect current working directory before Member cleanup: {error}"),
            )
        })?;
        check(&current, worktree)
    }
    #[cfg(not(windows))]
    {
        let _ = worktree;
        Ok(())
    }
}

#[cfg(any(windows, test))]
pub(super) fn check(current: &Path, worktree: &Path) -> Result<()> {
    if !inside(current, worktree) {
        return Ok(());
    }
    let current = display(current);
    let worktree = display(worktree);
    Err(Error::detailed(
        "concord.member.cwd",
        format!(
            "Current working directory `{current}` is inside target Member worktree `{worktree}`. On Windows, the parent shell holds an open directory handle that blocks worktree removal. Change your shell directory outside the Member seat (for example, to the Integration checkout or your home directory) before running `issue ship`, `delivery land`, or `member release`.",
        ),
        serde_json::json!({
            "current": current,
            "worktree": worktree,
        }),
    ))
}

pub(super) fn inside(current: &Path, target: &Path) -> bool {
    let current = resolve(current);
    let target = resolve(target);
    within(&current, &target, cfg!(windows))
}

pub(super) fn within(current: &Path, target: &Path, fold: bool) -> bool {
    if fold && let (Some(current), Some(target)) = (current.to_str(), target.to_str()) {
        let current = windows(current);
        let target = windows(target);
        return !target.is_empty()
            && current.len() >= target.len()
            && current[..target.len()] == target[..];
    }
    let current = native(current, fold);
    let target = native(target, fold);
    !target.is_empty() && current.len() >= target.len() && current[..target.len()] == target[..]
}

#[cfg(any(windows, test))]
fn display(path: &Path) -> String {
    let text = path.display().to_string();
    if let Some(rest) = strip(&text, r"\\?\UNC\") {
        return format!(r"\\{rest}");
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return rest.to_string();
    }
    text
}

fn resolve(path: &Path) -> PathBuf {
    if let Ok(canonical) = std::fs::canonicalize(path) {
        return canonical;
    }
    let mut tail = Vec::new();
    let mut cursor = Some(path);
    while let Some(ancestor) = cursor {
        if let Ok(canonical) = std::fs::canonicalize(ancestor) {
            let mut joined = canonical;
            for part in tail.into_iter().rev() {
                joined.push(part);
            }
            return joined;
        }
        if let Some(name) = ancestor.file_name() {
            tail.push(name.to_os_string());
        } else {
            break;
        }
        cursor = ancestor.parent();
    }
    path.to_path_buf()
}

fn windows(raw: &str) -> Vec<String> {
    let normalized = raw.replace('\\', "/");
    let (unc, body) = if let Some(rest) = strip(&normalized, "//?/unc/") {
        (true, rest)
    } else if let Some(rest) = normalized.strip_prefix("//?/") {
        (false, rest)
    } else if let Some(rest) = normalized.strip_prefix("//") {
        (true, rest)
    } else {
        (false, normalized.as_str())
    };
    let mut parts = Vec::new();
    let mut floor = 0usize;
    if unc {
        parts.push("//".to_string());
        floor = 1;
    } else if body.starts_with('/') {
        parts.push("/".to_string());
        floor = 1;
    }
    for segment in body.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.len() > floor {
                    parts.pop();
                } else {
                    parts.push("..".to_string());
                }
            }
            value => {
                let lowered = value.to_lowercase();
                if floor == 0 && parts.is_empty() && lowered.ends_with(':') {
                    floor = 1;
                }
                parts.push(lowered);
            }
        }
    }
    parts
}

fn strip<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    let head = value.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &value[prefix.len()..])
}

fn native(path: &Path, fold: bool) -> Vec<OsString> {
    let mut parts = Vec::new();
    let mut floor = 0usize;
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                parts.push(normalize(prefix.as_os_str(), fold));
                floor = parts.len();
            }
            Component::RootDir => {
                parts.push(OsString::from("/"));
                floor = parts.len();
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if parts.len() > floor {
                    parts.pop();
                } else {
                    parts.push(OsString::from(".."));
                }
            }
            Component::Normal(part) => parts.push(normalize(part, fold)),
        }
    }
    parts
}

fn normalize(value: &OsStr, fold: bool) -> OsString {
    if !fold {
        return value.to_os_string();
    }
    match value.to_str() {
        Some(text) => OsString::from(text.to_lowercase()),
        None => value.to_ascii_lowercase(),
    }
}
