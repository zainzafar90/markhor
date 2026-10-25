use std::collections::HashSet;

use zenro_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};
use crate::verdict_unseen::unseen;

const MAX_TEXT_BYTES: usize = 64 * 1024;

/* the turn's uuid first, then its exact text */
pub fn judge(entries: &[Entry], turn: &Turn<'_>, window_start: i64) -> Reconciled {
    if turn.compact {
        return judge_compact(entries, turn.uuid, window_start);
    }

    let by_uuid = entries
        .iter()
        .position(|entry| entry.uuid.as_deref() == Some(turn.uuid) && is_user(entry));

    if let Some(index) = by_uuid {
        return judge_turn(&entries[index + 1..], turn.shown);
    }

    let prompt = turn.prompt;
    let mut matches = Vec::new();

    for (index, entry) in entries.iter().enumerate() {
        let EntryKind::User {
            text: Some(text), ..
        } = &entry.kind
        else {
            continue;
        };

        if text != prompt {
            continue;
        }

        match entry.at {
            None => return unknown("ambiguous: the prompt has no readable time"),
            Some(at) if at >= window_start => matches.push(index),
            Some(_) => {}
        }
    }

    match matches.as_slice() {
        [] => Reconciled::NotStarted {
            evidence: "prompt not found in Claude's history".to_owned(),
        },
        [index] => judge_turn(&entries[index + 1..], turn.shown),
        many => unknown(&format!(
            "ambiguous: the prompt appears {} times in Claude's history",
            many.len()
        )),
    }
}

pub struct Turn<'a> {
    pub uuid: &'a str,
    pub prompt: &'a str,
    pub compact: bool,
    /* recovery returns only text after this */
    pub shown: &'a str,
}

fn is_user(entry: &Entry) -> bool {
    matches!(entry.kind, EntryKind::User { .. })
}

/* a compact sends no user text to find */
fn judge_compact(entries: &[Entry], uuid: &str, window_start: i64) -> Reconciled {
    let commands: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            entry.kind == EntryKind::CompactCommand
                && entry.at.is_some_and(|at| at >= window_start)
                && entry.uuid.as_deref().is_none_or(|id| id == uuid)
        })
        .map(|(index, _)| index)
        .collect();
    let [index] = commands.as_slice() else {
        return unknown("no unique compact command recorded after dispatch");
    };
    let compacted = entries[index + 1..]
        .iter()
        .take_while(|entry| {
            !matches!(
                entry.kind,
                EntryKind::CompactCommand | EntryKind::User { text: Some(_), .. }
            )
        })
        .any(|entry| {
            entry.kind == EntryKind::CompactBoundary
                && entry.at.is_some_and(|at| at >= window_start)
        });

    match compacted {
        true => Reconciled::Completed {
            evidence: "Claude compacted the session after dispatch".to_owned(),
            text: None,
        },
        false => unknown("no compaction recorded after dispatch"),
    }
}

fn judge_turn(after_prompt: &[Entry], shown: &str) -> Reconciled {
    let mut parts = Vec::new();
    let mut pending = HashSet::new();
    let mut last_stop: Option<&str> = None;

    for entry in after_prompt {
        match &entry.kind {
            EntryKind::User { text: Some(_), .. } => break,
            EntryKind::User { answered, .. } => {
                for id in answered {
                    pending.remove(id.as_str());
                }
            }
            EntryKind::Assistant {
                text: part,
                tool_uses,
                stop_reason,
            } => {
                parts.push(part.as_str());
                pending.extend(tool_uses.iter().map(String::as_str));
                last_stop = Some(stop_reason.as_deref().unwrap_or(""));
            }
            EntryKind::CompactBoundary | EntryKind::CompactCommand | EntryKind::Other => {}
        }
    }

    match last_stop {
        None => Reconciled::Interrupted {
            evidence: "prompt found, Claude never answered".to_owned(),
        },
        Some("end_turn") if pending.is_empty() => {
            let text = unseen(&parts, shown);

            Reconciled::Completed {
                evidence: "prompt found, Claude finished the turn".to_owned(),
                text: (!text.is_empty()).then(|| capped(text)),
            }
        }
        Some(_) => Reconciled::Interrupted {
            evidence: "prompt found, Claude did not finish the turn".to_owned(),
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
    use super::{MAX_TEXT_BYTES, capped};

    #[test]
    fn caps_text_on_a_char_boundary() {
        let text = format!("{}é", "a".repeat(MAX_TEXT_BYTES - 1));

        assert_eq!(capped(text).len(), MAX_TEXT_BYTES - 1);
        assert_eq!(capped("short".to_owned()), "short");
    }
}
