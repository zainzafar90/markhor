use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use markhor_contract::adapter::AdapterNote;
use markhor_contract::ids::ConversationId;

use crate::secrets::mask_fields::{mask_clipped, mask_in, mask_subagent};
use crate::secrets::mask_stream::SecretMask;

/* each chat's newest secrets, for parked notes */
#[derive(Default)]
pub struct ParkedMasks {
    masks: Mutex<HashMap<ConversationId, SecretMask>>,
}

impl ParkedMasks {
    /* empty keeps the old; it may linger */
    pub fn set(&self, conversation_id: ConversationId, mask: &SecretMask) {
        if mask.is_empty() {
            return;
        }

        let mut masks = self.masks.lock().unwrap_or_else(PoisonError::into_inner);

        masks.insert(conversation_id, mask.fresh());
    }

    pub fn mask(&self, note: AdapterNote) -> AdapterNote {
        let masks = self.masks.lock().unwrap_or_else(PoisonError::into_inner);

        match note {
            AdapterNote::ParkedReply {
                conversation_id,
                mut text,
            } => {
                if let Some(mask) = masks.get(&conversation_id) {
                    mask_in(mask, &mut text);
                }

                AdapterNote::ParkedReply {
                    conversation_id,
                    text,
                }
            }
            AdapterNote::ParkedToolCall {
                conversation_id,
                mut text,
            } => {
                if let Some(mask) = masks.get(&conversation_id) {
                    mask_clipped(mask, &mut text);
                }

                AdapterNote::ParkedToolCall {
                    conversation_id,
                    text,
                }
            }
            AdapterNote::ParkedSubagent {
                conversation_id,
                mut update,
            } => {
                if let Some(mask) = masks.get(&conversation_id) {
                    mask_subagent(mask, &mut update);
                }

                AdapterNote::ParkedSubagent {
                    conversation_id,
                    update,
                }
            }
            shared @ AdapterNote::SharedProcess { .. } => shared,
        }
    }
}

#[cfg(test)]
#[path = "notes-parked-masks-tests.rs"]
mod tests;
