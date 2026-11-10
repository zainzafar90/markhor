use markhor_contract::ids::CommandId;
use markhor_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};
use crate::verdict_turn::judge_turn;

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
        return judge_turn(&entries[index + 1..], turn);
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
        [index] => judge_turn(&entries[index + 1..], turn),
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
    /* only these steers are explained */
    pub steers: &'a [CommandId],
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

/* true: the tail past the cap was dropped */
pub(crate) fn capped(mut text: String) -> (String, bool) {
    if text.len() <= MAX_TEXT_BYTES {
        return (text, false);
    }

    let mut end = MAX_TEXT_BYTES;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);

    (text, true)
}

pub(crate) const CUT_NOTE: &str = "; the recovered text was cut at 64 KiB";

pub fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::reconcile::Reconciled;

    use super::{MAX_TEXT_BYTES, Turn, capped};
    use crate::history::{Entry, EntryKind};
    use crate::verdict_turn::judge_turn;

    fn finished(text: String) -> Vec<Entry> {
        vec![Entry {
            at: None,
            uuid: None,
            kind: EntryKind::Assistant {
                text,
                tool_uses: Vec::new(),
                stop_reason: Some("end_turn".to_owned()),
            },
        }]
    }

    #[test]
    fn recovered_text_cut_at_the_cap_says_so_in_its_evidence() {
        let turn = Turn {
            uuid: "u",
            prompt: "p",
            compact: false,
            shown: "",
            steers: &[],
        };

        let long = judge_turn(&finished("a".repeat(MAX_TEXT_BYTES + 1)), &turn);
        let short = judge_turn(&finished("a".repeat(MAX_TEXT_BYTES)), &turn);

        let Reconciled::Completed { evidence, text } = long else {
            panic!("expected completed");
        };

        let text = text.unwrap_or_default();

        assert_eq!(text.len(), MAX_TEXT_BYTES + '…'.len_utf8());
        assert!(text.ends_with('…'));
        assert!(evidence.contains("cut at 64 KiB"), "{evidence}");

        let Reconciled::Completed { evidence, .. } = short else {
            panic!("expected completed");
        };

        assert!(!evidence.contains("cut"), "{evidence}");
    }

    #[test]
    fn caps_text_on_a_char_boundary() {
        let text = format!("{}é", "a".repeat(MAX_TEXT_BYTES - 1));

        assert_eq!(capped(text), ("a".repeat(MAX_TEXT_BYTES - 1), true));
        assert_eq!(capped("short".to_owned()), ("short".to_owned(), false));
    }
}
