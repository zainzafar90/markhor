use std::collections::HashSet;

use markhor_contract::block::{Block, BlockKind};

/* ported from apps/web tool-summary.ts */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Command,
    Edit,
    Read,
    Search,
    Fetch,
    Todo,
    Other,
}

pub fn activity_of(name: &str) -> Activity {
    match name.to_lowercase().as_str() {
        "bash" | "shell" | "commandexecution" | "exec_command" | "local_shell" => Activity::Command,
        "edit" | "write" | "multiedit" | "notebookedit" | "filechange" | "apply_patch"
        | "patch" => Activity::Edit,
        "read" | "view" | "ls" | "list" => Activity::Read,
        "grep" | "glob" | "find" | "codesearch" | "websearch" => Activity::Search,
        "webfetch" => Activity::Fetch,
        "todowrite" | "update_plan" | "taskcreate" | "taskupdate" | "tasklist" => Activity::Todo,
        _ => Activity::Other,
    }
}

fn string_after(text: &str, from: usize) -> Option<(String, usize)> {
    let rest = text.get(from..)?;
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;

    Some((rest[start..end].to_owned(), from + end + 1))
}

/* "key": "value" for file_path, filePath or path */
fn keyed_paths(text: &str, out: &mut Vec<String>) {
    for key in ["\"file_path\"", "\"filePath\"", "\"path\""] {
        let mut at = 0;

        while let Some(found) = text[at..].find(key) {
            let after = at + found + key.len();
            let rest = text[after..].trim_start();

            at = after;

            let Some(colon) = rest.strip_prefix(':') else {
                continue;
            };

            if !colon.trim_start().starts_with('"') {
                continue;
            }

            let offset = text.len() - colon.len();

            if let Some((path, _)) = string_after(text, offset) {
                out.push(path.trim().to_owned());
            }
        }
    }
}

fn patch_paths(text: &str, out: &mut Vec<String>) {
    for marker in ["*** Add File: ", "*** Update File: ", "*** Delete File: "] {
        for part in text.split(marker).skip(1) {
            let end = part.find(['\\', '"', '\n']).unwrap_or(part.len());

            out.push(part[..end].trim().to_owned());
        }
    }
}

pub fn edit_paths(input: &str) -> Vec<String> {
    let mut paths = Vec::new();

    keyed_paths(input, &mut paths);
    patch_paths(input, &mut paths);
    paths.retain(|path| !path.is_empty());

    paths
}

#[derive(Default)]
struct Tally {
    counts: [usize; 7],
    failed: usize,
    blind: usize,
}

fn slot(activity: Activity) -> usize {
    activity as usize
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

fn count(tally: &mut Tally, files: &mut HashSet<String>, name: &str, input: &str, failed: bool) {
    let activity = activity_of(name);

    tally.counts[slot(activity)] += 1;
    tally.failed += usize::from(failed);

    if activity != Activity::Edit {
        return;
    }

    let paths = edit_paths(input);

    tally.blind += usize::from(paths.is_empty());
    files.extend(paths);
}

pub struct Call<'a> {
    pub name: &'a str,
    pub input: &'a str,
    pub failed: bool,
}

/* tests pin this exact wording */
pub fn summarize_tools(blocks: &[&Block]) -> String {
    let mut calls = Vec::new();
    let mut thoughts = 0;

    for block in blocks {
        match &block.kind {
            BlockKind::Tool {
                name,
                input_preview,
                is_error,
                ..
            } => calls.push(Call {
                name,
                input: input_preview,
                failed: *is_error == Some(true),
            }),
            BlockKind::Reasoning { .. } => thoughts += 1,
            _ => {}
        }
    }

    /* thinking between steps is not counted */
    summarize_calls(&calls, if calls.is_empty() { thoughts } else { 0 })
}

pub fn summarize_calls(calls: &[Call], thoughts: usize) -> String {
    let (mut tally, mut files) = (Tally::default(), HashSet::new());

    for call in calls {
        count(&mut tally, &mut files, call.name, call.input, call.failed);
    }

    let n = |activity| tally.counts[slot(activity)];

    let phrases = [
        match thoughts {
            0 => None,
            1 => Some("thought process".to_owned()),
            many => Some(format!("thought {many} times")),
        },
        (n(Activity::Command) > 0).then(|| {
            format!(
                "ran {}",
                plural(n(Activity::Command), "command", "commands")
            )
        }),
        (!files.is_empty()).then(|| format!("edited {}", plural(files.len(), "file", "files"))),
        (tally.blind > 0).then(|| format!("made {}", plural(tally.blind, "edit", "edits"))),
        (n(Activity::Read) > 0)
            .then(|| format!("read {}", plural(n(Activity::Read), "file", "files"))),
        (n(Activity::Search) > 0)
            .then(|| format!("searched {}", plural(n(Activity::Search), "time", "times"))),
        (n(Activity::Fetch) > 0)
            .then(|| format!("fetched {}", plural(n(Activity::Fetch), "page", "pages"))),
        (n(Activity::Todo) > 0).then(|| "updated todos".to_owned()),
        (n(Activity::Other) > 0).then(|| match n(Activity::Other) {
            1 => "used a tool".to_owned(),
            many => format!("used {many} tools"),
        }),
        (tally.failed > 0).then(|| format!("{} failed", tally.failed)),
    ];

    let text = phrases.into_iter().flatten().collect::<Vec<_>>().join(", ");

    let mut chars = text.chars();

    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "chat-tools-tests.rs"]
mod tests;
