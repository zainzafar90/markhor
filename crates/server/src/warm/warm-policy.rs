use std::collections::HashMap;
use std::time::{Duration, Instant};

use zenro_contract::adapter::TurnRequest;
use zenro_contract::agent_controls::TurnControls;
use zenro_contract::chat_settings::Subagents;
use zenro_contract::harness::Harness;
use zenro_contract::ids::ConversationId;
use zenro_contract::project::ReferenceDir;
use zenro_contract::warm::WarmChatsSettings;

pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/* any difference means a fresh process */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarmFingerprint {
    harness: Harness,
    cwd: String,
    model: Option<String>,
    references: Vec<ReferenceDir>,
    subagents: Subagents,
    controls: TurnControls,
}

impl WarmFingerprint {
    pub fn of(harness: Harness, request: &TurnRequest) -> Self {
        Self {
            harness,
            cwd: request.cwd.clone(),
            model: request.model.clone(),
            references: request.references.clone(),
            subagents: request.subagents,
            controls: request.controls.clone(),
        }
    }

    pub fn harness(&self) -> Harness {
        self.harness
    }
}

#[derive(Debug, Clone)]
pub struct WarmEntry {
    pub fingerprint: WarmFingerprint,
    pub parked_at: Instant,
}

pub type WarmEntries = HashMap<ConversationId, WarmEntry>;

/* a parked agent serves only the same settings */
pub fn can_reuse(entry: Option<&WarmEntry>, fingerprint: &WarmFingerprint) -> bool {
    entry.is_some_and(|entry| entry.fingerprint == *fingerprint)
}

/* least recently used first */
pub fn over_cap(entries: &WarmEntries, settings: WarmChatsSettings) -> Vec<ConversationId> {
    let keep = match (settings.enabled, settings.cap.limit()) {
        (false, _) => 0,
        (true, Some(limit)) => limit,
        (true, None) => return Vec::new(),
    };
    let mut oldest_first: Vec<(&ConversationId, &WarmEntry)> = entries.iter().collect();

    oldest_first.sort_by_key(|(_, entry)| entry.parked_at);

    let excess = oldest_first.len().saturating_sub(keep);

    oldest_first
        .into_iter()
        .take(excess)
        .map(|(id, _)| *id)
        .collect()
}

pub fn idle_past(entries: &WarmEntries, now: Instant, idle: Duration) -> Vec<ConversationId> {
    entries
        .iter()
        .filter(|(_, entry)| now.saturating_duration_since(entry.parked_at) >= idle)
        .map(|(id, _)| *id)
        .collect()
}

#[cfg(test)]
#[path = "warm-policy-tests.rs"]
mod tests;
