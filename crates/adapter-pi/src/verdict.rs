use std::collections::HashSet;

use zenro_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};
use crate::prompt_match::same_prompt;

const MAX_TEXT_BYTES: usize = 64 * 1024;

/* NotStarted only when pi saved nothing since dispatch */
pub fn judge(entries: &[Entry], prompt: &str, window_start: i64) -> Reconciled {
    let mut matches = Vec::new();
    let mut unmatched_since = false;

    for (index, entry) in entries.iter().enumerate() {
        let EntryKind::User { text } = &entry.kind else {
            continue;
        };

        if !same_prompt(text, prompt) {
            unmatched_since |= entry.at.is_none_or(|at| at >= window_start);

            continue;
        }

        match entry.at {
            None => return unknown("ambiguous: the prompt has no readable time"),
            Some(at) if at >= window_start => matches.push(index),
            Some(_) => {}
        }
    }

    match matches.as_slice() {
        [] if unmatched_since => unknown("pi saved a different prompt since dispatch"),
        [] => Reconciled::NotStarted {
            evidence: "prompt not found in pi's history".to_owned(),
        },
        [index] => judge_turn(&entries[index + 1..]),
        many => unknown(&format!(
            "ambiguous: the prompt appears {} times in pi's history",
            many.len()
        )),
    }
}

fn judge_turn(after_prompt: &[Entry]) -> Reconciled {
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
            EntryKind::Other => {}
        }
    }

    match last_stop {
        None => Reconciled::Interrupted {
            evidence: "prompt found, pi never answered".to_owned(),
        },
        Some("stop") if pending.is_empty() => Reconciled::Completed {
            evidence: "prompt found, pi finished the turn".to_owned(),
            text: (!text.is_empty()).then(|| capped(text)),
        },
        Some(_) => Reconciled::Interrupted {
            evidence: "prompt found, pi did not finish the turn".to_owned(),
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

    text
}

pub fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str, at: i64) -> Entry {
        Entry {
            at: Some(at),
            kind: EntryKind::User { text: text.into() },
        }
    }

    fn reply(stop: &str, calls: &[&str]) -> Entry {
        Entry {
            at: Some(20),
            kind: EntryKind::Assistant {
                text: "done".into(),
                tool_calls: calls.iter().map(|call| (*call).to_owned()).collect(),
                stop_reason: stop.into(),
            },
        }
    }

    fn result(call: &str) -> Entry {
        Entry {
            at: Some(21),
            kind: EntryKind::ToolResult {
                call_id: call.into(),
            },
        }
    }

    #[test]
    fn a_finished_turn_after_the_prompt_completes() {
        let entries = [
            user("go", 10),
            reply("toolUse", &["c"]),
            result("c"),
            reply("stop", &[]),
        ];

        assert!(matches!(
            judge(&entries, "go", 5),
            Reconciled::Completed { text: Some(text), .. } if text == "donedone"
        ));
    }

    #[test]
    fn unfinished_missing_and_repeated_prompts_are_not_completed() {
        let open_tool = [user("go", 10), reply("toolUse", &["c"])];
        let errored = [user("go", 10), reply("error", &[])];
        let silent = [user("go", 10)];
        let twice = [user("go", 10), user("go", 11)];

        assert!(matches!(
            judge(&open_tool, "go", 5),
            Reconciled::Interrupted { .. }
        ));
        assert!(matches!(
            judge(&errored, "go", 5),
            Reconciled::Interrupted { .. }
        ));
        assert!(matches!(
            judge(&silent, "go", 5),
            Reconciled::Interrupted { .. }
        ));
        assert!(matches!(judge(&twice, "go", 5), Reconciled::Unknown { .. }));
        assert!(matches!(
            judge(&silent, "go", 50),
            Reconciled::NotStarted { .. }
        ));
    }

    #[test]
    fn a_reference_prefix_matches_and_any_other_new_prompt_is_unknown() {
        let prefixed = [
            user("Reference (read-only): /r — hint\n\ngo", 10),
            reply("stop", &[]),
        ];
        let other = [user("go on", 10), reply("stop", &[])];

        assert!(matches!(
            judge(&prefixed, "go", 5),
            Reconciled::Completed { .. }
        ));
        assert!(matches!(judge(&other, "go", 5), Reconciled::Unknown { .. }));
        assert!(matches!(
            judge(&other, "go", 50),
            Reconciled::NotStarted { .. }
        ));
    }
}
