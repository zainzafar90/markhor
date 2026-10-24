use std::collections::HashSet;

use zenro_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};

const MAX_TEXT_BYTES: usize = 64 * 1024;

pub fn judge(entries: &[Entry], prompt: &str, window_start: i64) -> Reconciled {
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
        [index] => judge_turn(&entries[index + 1..]),
        many => unknown(&format!(
            "ambiguous: the prompt appears {} times in Claude's history",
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
                text.push_str(part);
                pending.extend(tool_uses.iter().map(String::as_str));
                last_stop = Some(stop_reason.as_deref().unwrap_or(""));
            }
            EntryKind::Other => {}
        }
    }

    match last_stop {
        None => Reconciled::Interrupted {
            evidence: "prompt found, Claude never answered".to_owned(),
        },
        Some("end_turn") if pending.is_empty() => Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text: (!text.is_empty()).then(|| capped(text)),
        },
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
