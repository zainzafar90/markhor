use std::collections::HashSet;

use markhor_contract::ids::RunId;
use markhor_contract::reconcile::Reconciled;
use uuid::Uuid;

use crate::history::{Entry, EntryKind};
use crate::steer_uuid::steer_uuid;
use crate::verdict::{CUT_NOTE, Turn, capped, unknown};
use crate::verdict_unseen::unseen;

/* the native uuids of the steers this run recorded */
fn sent_steers(turn: &Turn<'_>) -> HashSet<String> {
    let Ok(run) = Uuid::parse_str(turn.uuid) else {
        return HashSet::new();
    };

    turn.steers
        .iter()
        .map(|command| steer_uuid(RunId(run), *command).to_string())
        .collect()
}

/* the entries after the prompt, with this run's steers inside the turn */
pub fn judge_turn(after_prompt: &[Entry], turn: &Turn<'_>) -> Reconciled {
    let sent = sent_steers(turn);
    let mut parts = Vec::new();
    let mut pending = HashSet::new();
    let mut last_stop: Option<&str> = None;
    let mut steer_unanswered = false;

    for entry in after_prompt {
        match &entry.kind {
            EntryKind::User { text: Some(_), .. } => {
                let ours = entry.uuid.as_deref().is_some_and(|id| sent.contains(id));

                if ours {
                    steer_unanswered = true;
                } else {
                    return unknown("an input Markhor did not send follows the turn");
                }
            }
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
                steer_unanswered = false;
            }
            EntryKind::CompactBoundary | EntryKind::CompactCommand | EntryKind::Other => {}
        }
    }

    let text = unseen(&parts, turn.shown);
    let (text, cut) = capped(text);
    let text = (!text.is_empty()).then_some(text);
    let note = if cut { CUT_NOTE } else { "" };

    if steer_unanswered {
        return Reconciled::Interrupted {
            evidence: format!("prompt found, Claude never answered the last steer{note}"),
            text,
        };
    }

    match last_stop {
        None => Reconciled::Interrupted {
            evidence: format!("prompt found, Claude never answered{note}"),
            text,
        },
        Some("end_turn") if pending.is_empty() => Reconciled::Completed {
            evidence: format!("prompt found, Claude finished the turn{note}"),
            text,
        },
        Some(_) => Reconciled::Interrupted {
            evidence: format!("prompt found, Claude did not finish the turn{note}"),
            text,
        },
    }
}
