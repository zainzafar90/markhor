use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::agent_options::AgentOptions;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::project::ReferenceDir;
use markhor_contract::warm::WarmChatsSettings;

use crate::warm::files_stamp::{FileStamp, file_stamp};
use crate::warm::store::WarmProcess;

pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);
/* background work outlives the idle timeout */
pub const BUSY_PIN: Duration = Duration::from_secs(4 * 60 * 60);

/* launch settings differ: a fresh process */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarmFingerprint {
    harness: Harness,
    cwd: String,
    references: Vec<ReferenceDir>,
    subagents: Subagents,
    permission_mode: PermissionMode,
    plan: PlanMode,
    model: Option<String>,
    effort: Option<String>,
    /* launch flags; a change starts fresh */
    options: AgentOptions,
    /* parked agent holds no token; tools force fresh */
    tools: bool,
    /* another account's folder is another login */
    config_dir: Option<PathBuf>,
    /* another ACP agent is another program */
    acp_agent: Option<AcpAgentId>,
    /* fresh session must not continue the parked one */
    session: NativeSessionId,
    /* edited tool or settings files force fresh */
    files: FileStamp,
}

impl WarmFingerprint {
    pub fn of(harness: Harness, request: &TurnRequest) -> Self {
        Self {
            harness,
            cwd: request.cwd.clone(),
            references: request.references.clone(),
            subagents: request.subagents,
            permission_mode: request.controls.permission_mode,
            plan: request.controls.plan,
            model: request.model.clone(),
            effort: request.controls.effort.clone(),
            options: request.controls.options,
            tools: request.spawn.mcp.is_some(),
            config_dir: request.spawn.config_dir.clone(),
            acp_agent: request.spawn.acp_agent.clone(),
            session: request.native_session_id.clone(),
            files: file_stamp(harness, &request.cwd, request.spawn.config_dir.as_deref()),
        }
    }

    pub fn harness(&self) -> Harness {
        self.harness
    }

    pub fn acp_agent(&self) -> Option<&AcpAgentId> {
        self.acp_agent.as_ref()
    }

    pub fn config_dir(&self) -> Option<&Path> {
        self.config_dir.as_deref()
    }

    pub fn cwd(&self) -> &str {
        &self.cwd
    }

    /* a cleared model or effort cannot apply live */
    fn changes_live_to(&self, next: &Self) -> bool {
        let launch_same = Self {
            model: None,
            effort: None,
            ..self.clone()
        } == Self {
            model: None,
            effort: None,
            ..next.clone()
        };
        let cleared = |old: &Option<String>, new: &Option<String>| old.is_some() && new.is_none();

        /* options apply at launch, per model */
        let options_hold = self.model == next.model || self.options == AgentOptions::default();

        launch_same
            && options_hold
            && !cleared(&self.model, &next.model)
            && !cleared(&self.effort, &next.effort)
    }
}

#[derive(Debug, Clone)]
pub struct WarmEntry {
    pub fingerprint: WarmFingerprint,
    pub parked_at: Instant,
    pub generation: u64,
    /* None: the adapter runs no process */
    pub process: Option<WarmProcess>,
}

pub type WarmEntries = HashMap<ConversationId, WarmEntry>;

/* one parked agent, as eviction sees it */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarmCandidate {
    pub conversation_id: ConversationId,
    pub generation: u64,
    pub busy: bool,
    pub last_seen: Instant,
}

pub type Victim = (ConversationId, u64);

pub fn can_reuse(
    entry: Option<&WarmEntry>,
    fingerprint: &WarmFingerprint,
    model_in_place: bool,
) -> bool {
    entry.is_some_and(|entry| {
        entry.fingerprint == *fingerprint
            || (model_in_place && entry.fingerprint.changes_live_to(fingerprint))
    })
}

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

#[cfg(test)]
#[path = "warm-fingerprint-tests.rs"]
mod fingerprint_tests;
#[cfg(test)]
#[path = "warm-policy-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "warm-tools-tests.rs"]
mod tools_tests;

#[cfg(test)]
#[path = "warm-busy-cap-tests.rs"]
mod busy_cap_tests;

#[cfg(test)]
#[path = "warm-files-tests.rs"]
mod files_tests;

#[cfg(test)]
#[path = "warm-off-list-tests.rs"]
mod off_list_tests;
