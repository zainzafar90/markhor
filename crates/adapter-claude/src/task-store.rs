/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value, json};

/* the server keeps at most this many items */
const MAX_TASKS: usize = 500;
const MAX_FILE_BYTES: u64 = 64 * 1024;

pub const LIST_ID_ENV: &str = "CLAUDE_CODE_TASK_LIST_ID";

#[derive(Debug, Deserialize)]
struct TaskFile {
    id: String,
    subject: String,
    status: String,
    #[serde(default)]
    metadata: Option<Map<String, Value>>,
}

/* Claude's own to-do files for one task list */
#[derive(Debug, Clone)]
pub struct TaskStore {
    dir: PathBuf,
}

impl TaskStore {
    pub fn new(config_root: &Path, list_id: Option<&str>, session_id: &str) -> Self {
        let id = list_id
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .unwrap_or(session_id);

        Self {
            dir: config_root.join("tasks").join(safe_name(id)),
        }
    }

    /* None: no readable store */
    pub fn list_json(&self) -> Option<String> {
        let names = match numbered_files(&self.dir) {
            Ok(names) => names,
            Err(error) => {
                tracing::debug!(%error, "claude task folder unreadable");

                return None;
            }
        };
        let tasks: Vec<Value> = names
            .iter()
            .filter_map(|name| read_task(&self.dir.join(name)))
            .take(MAX_TASKS)
            .collect();

        Some(json!({ "tasks": tasks }).to_string())
    }
}

fn safe_name(id: &str) -> String {
    id.chars()
        .map(
            |c| match c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                true => c,
                false => '-',
            },
        )
        .collect()
}

fn numbered_files(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut numbered: Vec<(u64, String)> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let number = name
            .strip_suffix(".json")
            .filter(|stem| !stem.is_empty() && stem.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|stem| stem.parse().ok());

        if let Some(number) = number {
            numbered.push((number, name));
        }
    }

    numbered.sort();

    Ok(numbered.into_iter().map(|(_, name)| name).collect())
}

fn read_task(path: &Path) -> Option<Value> {
    let mut text = String::new();

    fs::File::open(path)
        .ok()?
        .take(MAX_FILE_BYTES)
        .read_to_string(&mut text)
        .ok()?;

    let task: TaskFile = serde_json::from_str(&text).ok()?;
    let (id, subject) = (task.id.trim(), task.subject.trim());
    let known = ["pending", "in_progress", "completed"].contains(&task.status.as_str());
    let internal = task
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.get("_internal"))
        .is_some_and(truthy);

    if id.is_empty() || subject.is_empty() || !known || internal {
        return None;
    }

    Some(json!({ "id": id, "subject": subject, "status": task.status }))
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}
