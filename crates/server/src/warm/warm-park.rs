use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use markhor_contract::agent_mcp::McpToken;
use markhor_contract::ids::ConversationId;

use crate::process::own::ProcessIdentity;
use crate::sync::poison_lock::lock;
use crate::warm::chats::{TurnWarmth, WarmChats};
use crate::warm::policy::{WarmCandidate, WarmEntry, WarmFingerprint, over_cap};
use crate::warm::store::{WarmProcess, is_archived, record_warm};

impl WarmChats {
    /* recorded first: no live agent without an owner */
    pub(super) async fn park(
        self: &Arc<Self>,
        conversation_id: ConversationId,
        fingerprint: WarmFingerprint,
        identity: ProcessIdentity,
    ) {
        let harness = fingerprint.harness();
        let process = match identity {
            ProcessIdentity::NoProcess => None,
            ProcessIdentity::Known(owned) => Some(WarmProcess {
                conversation_id,
                process_group: owned.process_group,
                start_marker: owned.start_marker,
            }),
            ProcessIdentity::Unknown => {
                tracing::warn!(%conversation_id, "agent identity unknown; ended, not parked");

                return self.release_unrecorded(conversation_id, harness).await;
            }
        };

        if let Some(parked) = process.clone()
            && let Err(error) = self.store.write(move |tx| record_warm(tx, &parked)).await
        {
            tracing::error!(%conversation_id, %error, "warm agent unrecorded; ended, not parked");

            return self.release_unrecorded(conversation_id, harness).await;
        }

        let generation = self.next_generation();
        let entry = WarmEntry {
            fingerprint,
            parked_at: Instant::now(),
            generation,
            process,
        };

        self.publish(conversation_id, entry);

        /* checked after insert: archive and shutdown release after */
        if self.closed.load(Ordering::SeqCst) || self.archived(conversation_id).await {
            tracing::info!(%conversation_id, "chat archived or server closing; not kept warm");

            return self.release(conversation_id, Some(generation)).await;
        }

        tracing::info!(%conversation_id, "agent parked warm");
        self.evict();
    }

    /* parks under lock so release finds it */
    pub(super) fn publish(&self, conversation_id: ConversationId, entry: WarmEntry) {
        let mut entries = lock(&self.entries);

        entries.insert(conversation_id, entry);
        self.mcp.park_chat(conversation_id);
    }

    /* tools off: nothing to carry */
    pub(super) fn can_adopt(
        &self,
        conversation_id: ConversationId,
        minted: Option<&McpToken>,
    ) -> bool {
        minted.is_none_or(|_| self.mcp.has_parked(conversation_id))
    }

    /* fresh token dies only after proven reuse */
    pub(super) fn settle_token(&self, warmth: &TurnWarmth, identity: &ProcessIdentity) {
        let Some(minted) = &warmth.minted else {
            return;
        };
        let reused = warmth
            .reused
            .as_ref()
            .is_some_and(|entry| same_process(entry, identity));

        match reused {
            true if self.mcp.adopt_parked(
                warmth.conversation_id,
                warmth.run_id,
                minted.reveal(),
            ) => {}
            true => tracing::warn!(chat = %warmth.conversation_id, "parked token gone at reuse"),
            false => self.mcp.revoke_parked(warmth.conversation_id),
        }
    }

    async fn archived(&self, conversation_id: ConversationId) -> bool {
        let archived = self
            .store
            .read(move |conn| is_archived(conn, conversation_id))
            .await;

        archived.unwrap_or_else(|error| {
            tracing::error!(%conversation_id, %error, "archival unknown; not kept warm");

            true
        })
    }

    /* victims leave now; their stops run behind */
    pub(super) fn evict(self: &Arc<Self>) {
        let victims = over_cap(&self.candidates(), self.settings());

        for (conversation_id, generation) in victims {
            tracing::info!(%conversation_id, "warm cap reached; ending the least used");
            self.release_behind(conversation_id, generation);
        }
    }

    pub(super) fn candidates(&self) -> Vec<WarmCandidate> {
        let parked: Vec<(ConversationId, WarmEntry)> = lock(&self.entries)
            .iter()
            .map(|(id, entry)| (*id, entry.clone()))
            .collect();

        parked
            .into_iter()
            .map(|(conversation_id, entry)| {
                let activity = self
                    .adapters
                    .get(entry.fingerprint.harness())
                    .and_then(|adapter| adapter.warm_activity(conversation_id));
                let output = activity.and_then(|activity| activity.last_output);

                WarmCandidate {
                    conversation_id,
                    generation: entry.generation,
                    busy: activity.is_some_and(|activity| activity.busy),
                    wakeup: self.wakeup_pending(conversation_id),
                    last_seen: output.map_or(entry.parked_at, |at| at.max(entry.parked_at)),
                }
            })
            .collect()
    }
}

/* no recorded process either side: nothing compared */
fn same_process(entry: &WarmEntry, identity: &ProcessIdentity) -> bool {
    match (&entry.process, identity) {
        (None, ProcessIdentity::NoProcess) => true,
        (Some(parked), ProcessIdentity::Known(owned)) => {
            parked.process_group == owned.process_group && parked.start_marker == owned.start_marker
        }
        _ => false,
    }
}
