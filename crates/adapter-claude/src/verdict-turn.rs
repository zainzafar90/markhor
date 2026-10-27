use std::collections::HashSet;

use uuid::Uuid;
use zenro_contract::ids::RunId;
use zenro_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};
use crate::steer_uuid::is_steer_of;
use crate::verdict::{Turn, capped, unknown};
use crate::verdict_unseen::unseen;

/* Claude's stop of a tool still running ends the turn; nothing after is ours */
fn stopped_open_tool(text: &str, pending: &HashSet<&str>) -> bool {
    !pending.is_empty() && text.starts_with("[Request interrupted by user")
}

/* the entries after the prompt, with this run's steers inside the turn */
pub fn judge_turn(after_prompt: &[Entry], turn: &Turn<'_>) -> Reconciled {
    let run = Uuid::parse_str(turn.uuid).ok().map(RunId);
    let mut parts = Vec::new();
    let mut pending = HashSet::new();
    let mut last_stop: Option<&str> = None;
    let mut steer_unanswered = false;

    for entry in after_prompt {
        match &entry.kind {
            EntryKind::User {
                text: Some(text), ..
            } => {
                let ours = run
                    .zip(entry.uuid.as_deref())
                    .is_some_and(|(run, id)| is_steer_of(run, id));

                if ours {
                    steer_unanswered = true;
                } else if stopped_open_tool(text, &pending) {
                    break;
                } else {
                    return unknown("an input Zenro did not send follows the turn");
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
    let text = (!text.is_empty()).then(|| capped(text));

    if steer_unanswered {
        return Reconciled::Interrupted {
            evidence: "prompt found, Claude never answered the last steer".to_owned(),
            text,
        };
    }

    match last_stop {
        None => Reconciled::Interrupted {
            evidence: "prompt found, Claude never answered".to_owned(),
            text,
        },
        Some("end_turn") if pending.is_empty() => Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text,
        },
        Some(_) => Reconciled::Interrupted {
            evidence: "prompt found, Claude did not finish the turn".to_owned(),
            text,
        },
    }
}
