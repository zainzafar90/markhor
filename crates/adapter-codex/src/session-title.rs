/* ported from T3 Code (MIT): apps/server/src/project/AgentSessionScanner.ts */
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::Path;

use markhor_contract::session_lines::tail_lines;
use serde::Deserialize;

const INDEX_FILE: &str = "session_index.jsonl";
/* only the newest megabyte of renames is read */
const MAX_INDEX_BYTES: u64 = 1024 * 1024;
const BLOCK_TAGS: [&str; 5] = [
    "recommended_plugins",
    "environment_context",
    "user_instructions",
    "INSTRUCTIONS",
    "in-app-browser-context",
];
const AGENTS_HEADING: &str = "# AGENTS.md instructions";
const REQUEST_MARKER: &str = "## My request for Codex:";

#[derive(Deserialize)]
struct Entry {
    id: String,
    thread_name: String,
}

/* thread id to its newest nonempty name */
pub fn read_thread_names(home: &Path) -> HashMap<String, String> {
    match tail_lines(&home.join(INDEX_FILE), MAX_INDEX_BYTES) {
        Ok(lines) => thread_names(&lines),
        Err(error) if error.kind() == ErrorKind::NotFound => HashMap::new(),
        Err(error) => {
            tracing::warn!(%error, "could not read the codex session index");

            HashMap::new()
        }
    }
}

/* Codex appends one line per rename */
pub fn thread_names(lines: &[String]) -> HashMap<String, String> {
    let mut names = HashMap::new();

    for line in lines {
        let Ok(entry) = serde_json::from_str::<Entry>(line) else {
            continue;
        };
        let name = entry.thread_name.trim();

        if !name.is_empty() {
            names.insert(entry.id, name.to_owned());
        }
    }

    names
}

/* leading setup blocks are context, not the request */
pub fn without_preamble(text: &str) -> &str {
    let mut rest = text;

    while let Some(next) = skip_setup(rest) {
        rest = next;
    }

    rest
}

fn skip_setup(text: &str) -> Option<&str> {
    let text = text.trim_start();

    if text.starts_with(AGENTS_HEADING) {
        return Some(text.find('\n').map_or("", |end| &text[end..]));
    }

    if let Some(after) = text.strip_prefix(REQUEST_MARKER) {
        return Some(after);
    }

    skip_block(text)
}

fn skip_block(text: &str) -> Option<&str> {
    let open = text.strip_prefix('<')?;
    let tag = BLOCK_TAGS.iter().find(|tag| {
        open.strip_prefix(**tag)
            .is_some_and(|rest| rest.starts_with(['>', ' ', '\t', '\n', '\r']))
    })?;
    let close = format!("</{tag}>");
    let end = open.find(&close)?;

    if open.find('>')? > end {
        return None;
    }

    Some(&open[end + close.len()..])
}

#[cfg(test)]
#[path = "session-title-tests.rs"]
mod tests;
