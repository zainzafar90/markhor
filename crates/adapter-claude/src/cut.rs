use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use markhor_contract::adapter::{CutError, CutPoint, CutQuery};
use serde::Deserialize;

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

/* read-only: the message just before the dropped turn's prompt */
pub fn resolve_cut(config_root: Option<&Path>, query: &CutQuery) -> Result<CutPoint, CutError> {
    let root = config_root
        .ok_or_else(|| CutError::Unreadable("Claude's config folder is not known".to_owned()))?;
    let session = &query.native_session_id.0;
    let path = find_session_file(root, session)
        .map_err(|error| CutError::Unreadable(format!("Claude's history is unreadable: {error}")))?
        .ok_or_else(|| CutError::NotFound("Claude's history file for this chat is gone".into()))?;
    let file = File::open(&path).map_err(|error| {
        CutError::Unreadable(format!("Claude's history is unreadable: {error}"))
    })?;

    find_cut(BufReader::new(file), &query.drops_run.to_string())
}

fn find_cut(reader: impl BufRead, prompt_uuid: &str) -> Result<CutPoint, CutError> {
    let mut seen: HashMap<String, (Option<String>, bool)> = HashMap::new();
    let marker = format!("\"{prompt_uuid}\"");

    for line in reader.lines() {
        let line = line.map_err(|error| CutError::Unreadable(error.to_string()))?;
        let Ok(entry) = serde_json::from_str::<Slim>(&line) else {
            continue;
        };
        let Some(uuid) = entry.uuid.clone() else {
            continue;
        };

        if uuid == prompt_uuid && line.contains(&marker) {
            return walk_up(&seen, entry);
        }

        seen.insert(
            uuid,
            (entry.parent, is_message(&entry.kind, entry.sidechain)),
        );
    }

    Err(CutError::NotFound(
        "that turn is not in Claude's history".to_owned(),
    ))
}

fn is_message(kind: &str, sidechain: bool) -> bool {
    !sidechain && MESSAGE_KINDS.contains(&kind)
}

/* parents that are not messages (attachments, hooks) are skipped */
fn walk_up(
    seen: &HashMap<String, (Option<String>, bool)>,
    prompt: Slim,
) -> Result<CutPoint, CutError> {
    if prompt.kind != "user" || prompt.sidechain {
        return Err(CutError::NotFound(
            "that turn is not a top-level prompt in Claude's history".to_owned(),
        ));
    }

    let mut next = prompt.parent;

    while let Some(uuid) = next {
        match seen.get(&uuid) {
            Some((_, true)) => return Ok(Some(uuid)),
            Some((parent, false)) => next = parent.clone(),
            None => break,
        }
    }

    Err(CutError::NotFound(
        "nothing comes before that turn in Claude's history".to_owned(),
    ))
}

#[cfg(test)]
#[path = "cut-tests.rs"]
mod tests;
