use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::agent_options::AgentOptions;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::project::ReferenceDir;
use markhor_contract::project_env::ProjectEnv;

use crate::warm::files_stamp::{FileStamp, file_stamp};
use crate::warm::store::WarmProcess;

pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);
/* background work outlives the idle timeout */
pub const BUSY_PIN: Duration = Duration::from_secs(4 * 60 * 60);
/* hard ceiling on holding an agent for its own wake-up */
pub const WAKEUP_PIN: Duration = Duration::from_secs(2 * 60 * 60);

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
    /* keyed hash; a parked agent keeps old env */
    env: u64,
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
            env: env_hash(&request.spawn.env),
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

fn env_hash(env: &ProjectEnv) -> u64 {
    static KEYS: OnceLock<RandomState> = OnceLock::new();

    KEYS.get_or_init(RandomState::new)
        .hash_one(env.pairs().collect::<Vec<_>>())
}

#[derive(Debug, Clone)]
pub struct WarmEntry {
    pub fingerprint: WarmFingerprint,
    pub parked_at: Instant,
    pub generation: u64,
    /* None: the adapter runs no process */
    pub process: Option<WarmProcess>,
}

pub use crate::warm::evict::{Victim, WarmCandidate, idle_past, over_cap};

pub type WarmEntries = HashMap<ConversationId, WarmEntry>;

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
