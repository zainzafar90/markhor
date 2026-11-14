use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use markhor_contract::adapter::AdapterNote;
use markhor_contract::ids::ConversationId;
use markhor_contract::parked_step::ParkedStep;

use crate::secrets::mask_fields::{mask_clipped, mask_in, mask_json_text, mask_subagent};
use crate::secrets::mask_stream::SecretMask;

/* every secret each chat's agents were given */
#[derive(Default)]
pub struct ParkedMasks {
    masks: Mutex<HashMap<ConversationId, SecretMask>>,
}

impl ParkedMasks {
    /* before start; queued older notes keep theirs */
    pub fn set(&self, conversation_id: ConversationId, mask: &SecretMask) {
        let mut masks = self.masks.lock().unwrap_or_else(PoisonError::into_inner);
        let joined = known_and(&masks, conversation_id, mask);

        masks.insert(conversation_id, joined);
    }

    /* a resumed session may repeat old secrets */
    pub fn with_known(&self, conversation_id: ConversationId, mask: &SecretMask) -> SecretMask {
        let masks = self.masks.lock().unwrap_or_else(PoisonError::into_inner);

        known_and(&masks, conversation_id, mask)
    }

    /* none: no mask registered, so never shown */
    pub fn mask(&self, note: AdapterNote) -> Option<AdapterNote> {
        let Some((conversation_id, kind)) = parked_chat(&note) else {
            return Some(note);
        };
        let masks = self.masks.lock().unwrap_or_else(PoisonError::into_inner);

        match masks.get(&conversation_id) {
            Some(mask) => Some(masked(mask, note)),
            None => {
                tracing::error!(%conversation_id, kind, "parked note dropped: chat has no secret mask");

                None
            }
        }
    }
}

fn known_and(
    masks: &HashMap<ConversationId, SecretMask>,
    conversation_id: ConversationId,
    mask: &SecretMask,
) -> SecretMask {
    match masks.get(&conversation_id) {
        Some(known) => known.joined(mask),
        None => mask.fresh(),
    }
}

fn parked_chat(note: &AdapterNote) -> Option<(ConversationId, &'static str)> {
    match note {
        AdapterNote::ParkedReply {
            conversation_id, ..
        } => Some((*conversation_id, "reply")),
        AdapterNote::ParkedStep {
            conversation_id, ..
        } => Some((*conversation_id, "step")),
        AdapterNote::ParkedSubagent {
            conversation_id, ..
        } => Some((*conversation_id, "sub-agent")),
        /* empty list: no text to mask */
        AdapterNote::BackgroundTasks {
            conversation_id,
            tasks,
        } if !tasks.is_empty() => Some((*conversation_id, "background tasks")),
        AdapterNote::BackgroundTasks { .. }
        | AdapterNote::Awake { .. }
        | AdapterNote::Wakeup { .. }
        | AdapterNote::SharedProcess { .. } => None,
    }
}

fn masked(mask: &SecretMask, mut note: AdapterNote) -> AdapterNote {
    match &mut note {
        AdapterNote::ParkedReply { text, .. } => mask_in(mask, text),
        AdapterNote::ParkedStep { step, .. } => mask_step(mask, step),
        AdapterNote::ParkedSubagent { update, .. } => mask_subagent(mask, update),
        AdapterNote::BackgroundTasks { tasks, .. } => {
            for task in tasks {
                mask_in(mask, &mut task.description);
            }
        }
        AdapterNote::Awake { .. }
        | AdapterNote::Wakeup { .. }
        | AdapterNote::SharedProcess { .. } => {}
    }

    note
}

/* as a turn's tool call and result */
fn mask_step(mask: &SecretMask, step: &mut ParkedStep) {
    match step {
        ParkedStep::Call { name, input, .. } => {
            mask_clipped(mask, name);
            *input = mask_json_text(mask, input);
        }
        ParkedStep::Result { output, .. } => mask_clipped(mask, output),
    }
}

#[cfg(test)]
#[path = "notes-background-masks-tests.rs"]
mod background_tests;
#[cfg(test)]
#[path = "notes-parked-masks-tests.rs"]
mod tests;
