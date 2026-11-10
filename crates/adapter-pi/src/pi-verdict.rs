use std::collections::HashSet;

use markhor_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};
use crate::prompt_match::same_prompt;

const MAX_TEXT_BYTES: usize = 64 * 1024;
const CLOCK_SLACK_MS: i64 = 5_000;

/* slack entries are never affirmative evidence */
pub fn judge(entries: &[Entry], prompt: &str, dispatched: i64, shown: &str) -> Reconciled {
    let window_start = dispatched - CLOCK_SLACK_MS;
    let mut matches: Vec<(usize, i64)> = Vec::new();
    let mut unmatched_early = false;
    let mut unmatched_newer = false;

    for (index, entry) in entries.iter().enumerate() {
        let EntryKind::User { text } = &entry.kind else {
            continue;
        };

        if entry.at.is_some_and(|at| at < window_start) {
            continue;
        }

        if !same_prompt(text, prompt) {
            match entry.at {
                Some(at) if at < dispatched && matches.is_empty() => unmatched_early = true,
                _ => unmatched_newer = true,
            }

            continue;
        }

        let Some(at) = entry.at else {
            return unknown("ambiguous: the prompt has no readable time");
        };

        matches.push((index, at));
    }

    if unmatched_newer || (matches.is_empty() && unmatched_early) {
        return unknown("pi saved a different prompt since dispatch");
    }

    match matches.as_slice() {
        [] => Reconciled::NotStarted {
            evidence: "prompt not found in pi's history".to_owned(),
        },
        [(_, at)] if *at < dispatched => unknown("ambiguous: the prompt was saved before dispatch"),
        [(index, _)] => judge_turn(&entries[index + 1..], shown),
        many => unknown(&format!(
            "ambiguous: the prompt appears {} times in pi's history",
            many.len()
        )),
    }
}

fn judge_turn(after_prompt: &[Entry], shown: &str) -> Reconciled {
    let mut text = String::new();
    let mut pending = HashSet::new();
    let mut last_stop: Option<&str> = None;

    for entry in after_prompt {
        match &entry.kind {
            EntryKind::User { .. } => break,
            EntryKind::ToolResult { call_id } => {
                pending.remove(call_id.as_str());
            }
            EntryKind::Assistant {
                text: part,
                tool_calls,
                stop_reason,
            } => {
                text.push_str(part);
                pending.extend(tool_calls.iter().map(String::as_str));
                last_stop = Some(stop_reason);
            }
            EntryKind::Compaction | EntryKind::Other => {}
        }
    }

    let text = text.strip_prefix(shown).unwrap_or(&text);

    match last_stop {
        None => Reconciled::Interrupted {
            evidence: "prompt found, pi never answered".to_owned(),
            text: None,
        },
        Some("stop") if pending.is_empty() => Reconciled::Completed {
            evidence: "prompt found, pi finished the turn".to_owned(),
            text: (!text.is_empty()).then(|| capped(text.to_owned())),
        },
        Some(_) => Reconciled::Interrupted {
            evidence: "prompt found, pi did not finish the turn".to_owned(),
            text: None,
        },
    }
}

fn capped(mut text: String) -> String {
    if text.len() <= MAX_TEXT_BYTES {
        return text;
    }

    let mut end = MAX_TEXT_BYTES;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);
    text.push('…');

    text
}

/* a compact sends no user text to find */
pub fn judge_compaction(entries: &[Entry], dispatched: i64) -> Reconciled {
    let saved = entries.iter().any(|entry| {
        entry.kind == EntryKind::Compaction && entry.at.is_some_and(|at| at >= dispatched)
    });

    match saved {
        true => Reconciled::Completed {
            evidence: "pi saved a compaction after dispatch".to_owned(),
            text: None,
        },
        false => unknown("no compaction saved since dispatch"),
    }
}

pub fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}
