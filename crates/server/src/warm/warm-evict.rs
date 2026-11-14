use std::time::Instant;

use markhor_contract::ids::ConversationId;
use markhor_contract::warm::WarmChatsSettings;

use crate::warm::policy::{BUSY_PIN, IDLE_TIMEOUT, WAKEUP_PIN};

/* one parked agent, as eviction sees it */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarmCandidate {
    pub conversation_id: ConversationId,
    pub generation: u64,
    pub busy: bool,
    /* its own wake-up is still pending */
    pub wakeup: bool,
    pub last_seen: Instant,
}

pub type Victim = (ConversationId, u64);

/* idle, then waiting, then busy; least recently seen first */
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

    first_out.sort_by_key(|candidate| (candidate.busy, candidate.wakeup, candidate.last_seen));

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
            let window = match (candidate.busy, candidate.wakeup) {
                (true, _) => BUSY_PIN,
                (false, true) => WAKEUP_PIN,
                (false, false) => IDLE_TIMEOUT,
            };

            now.saturating_duration_since(candidate.last_seen) >= window
        })
        .map(|candidate| (candidate.conversation_id, candidate.generation))
        .collect()
}
