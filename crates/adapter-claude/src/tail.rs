use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;
use zenro_contract::adapter::{CutError, TailQuery};
use zenro_contract::ids::RunId;

use crate::transcript::find_session_file;

/* only these lines are conversation messages --resume-session-at accepts */
const MESSAGE_KINDS: [&str; 3] = ["assistant", "user", "system"];

#[derive(Debug, Deserialize)]
struct Slim {
    #[serde(default)]
    uuid: Option<String>,
    #[serde(rename = "parentUuid", default)]
    parent: Option<String>,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(rename = "isSidechain", default)]
    sidechain: bool,
}

/* read-only: the turn's last message, kept by a fork inclusive */
pub fn resolve_tail(config_root: Option<&Path>, query: &TailQuery) -> Result<String, CutError> {
    let root = config_root
        .ok_or_else(|| CutError::Unreadable("Claude's config folder is not known".to_owned()))?;
    let path = find_session_file(root, &query.native_session_id.0)
        .map_err(|error| CutError::Unreadable(format!("Claude's history is unreadable: {error}")))?
        .ok_or_else(|| CutError::NotFound("Claude's history file for this chat is gone".into()))?;
    let file = File::open(&path).map_err(|error| {
        CutError::Unreadable(format!("Claude's history is unreadable: {error}"))
    })?;
    let later: Vec<String> = query.later_runs.iter().map(RunId::to_string).collect();

    find_tail(BufReader::new(file), &query.run_id.to_string(), &later)
}

/* the turn ends before the first later run's prompt the file holds */
fn find_tail(
    reader: impl BufRead,
    prompt_uuid: &str,
    later: &[String],
) -> Result<String, CutError> {
    let mut parents: HashMap<String, Option<String>> = HashMap::new();
    let mut messages: Vec<String> = Vec::new();
    let mut found = false;
    let marker = format!("\"{prompt_uuid}\"");

    for line in reader.lines() {
        let line = line.map_err(|error| CutError::Unreadable(error.to_string()))?;

        if line.trim().is_empty() || (!found && !line.contains(&marker)) {
            continue;
        }

        let entry = match serde_json::from_str::<Slim>(&line) {
            Ok(entry) => entry,
            Err(error) if found && serde_json::from_str::<Value>(&line).is_err() => {
                return Err(CutError::Unreadable(format!(
                    "Claude's history has an unreadable record: {error}"
                )));
            }
            Err(_) => continue,
        };
        let Some(uuid) = entry.uuid.clone() else {
            continue;
        };
        let top_level = entry.kind == "user" && !entry.sidechain;
        let message = !entry.sidechain && MESSAGE_KINDS.contains(&entry.kind.as_str());

        if found && top_level && later.contains(&uuid) {
            break;
        }

        if uuid == prompt_uuid && line.contains(&marker) && top_level {
            found = true;
        }

        if !found {
            continue;
        }

        parents.insert(uuid.clone(), entry.parent);

        if message {
            messages.push(uuid);
        }
    }

    if !found {
        return Err(CutError::NotFound(
            "that turn is not in Claude's history".to_owned(),
        ));
    }

    messages
        .into_iter()
        .rev()
        .find(|uuid| descends_from(&parents, uuid, prompt_uuid))
        .ok_or_else(|| CutError::NotFound("that turn has no message in Claude's history".into()))
}

fn descends_from(parents: &HashMap<String, Option<String>>, from: &str, prompt: &str) -> bool {
    let mut next = Some(from.to_owned());

    for _ in 0..=parents.len() {
        let Some(uuid) = next else {
            return false;
        };

        if uuid == prompt {
            return true;
        }

        next = parents.get(&uuid).cloned().flatten();
    }

    false
}

#[cfg(test)]
#[path = "tail-tests.rs"]
mod tests;
