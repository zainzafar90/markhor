use std::time::Instant;

use markhor_contract::ids::ConversationId;
use markhor_contract::warm::WarmChatsSettings;

use crate::warm::policy::{BUSY_PIN, IDLE_TIMEOUT};

/* one parked agent, as eviction sees it */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarmCandidate {
    pub conversation_id: ConversationId,
    pub generation: u64,
    pub busy: bool,
    pub last_seen: Instant,
}

pub type Victim = (ConversationId, u64);

/* idle before busy, then least recently seen */
pub fn over_cap(candidates: &[WarmCandidate], settings: WarmChatsSettings) -> Vec<Victim> {
    let keep = match (settings.enabled, settings.cap.limit()) {
        /* off still spares running background work */
        (false, _) => {
            return candidates
                .iter()
                .filter(|candidate| !candidate.busy)
                .map(|candidate| (candidate.conversation_id, candidate.generation))
                .collect();
        }
        (true, Some(limit)) => limit,
        (true, None) => return Vec::new(),
    };
    let mut first_out = candidates.to_vec();

    first_out.sort_by_key(|candidate| (candidate.busy, candidate.last_seen));

    let excess = first_out.len().saturating_sub(keep);

    first_out
        .into_iter()
        .filter(|candidate| !candidate.busy)
        .take(excess)
        .map(|candidate| (candidate.conversation_id, candidate.generation))
        .collect()
}

pub fn idle_past(candidates: &[WarmCandidate], now: Instant) -> Vec<Victim> {
    candidates
        .iter()
        .filter(|candidate| {
            let window = if candidate.busy {
                BUSY_PIN
            } else {
                IDLE_TIMEOUT
            };

            now.saturating_duration_since(candidate.last_seen) >= window
        })
        .map(|candidate| (candidate.conversation_id, candidate.generation))
        .collect()
}
