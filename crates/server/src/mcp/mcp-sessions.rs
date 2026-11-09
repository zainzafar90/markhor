use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, OnceLock};

use markhor_contract::agent_mcp::{McpAttach, McpToken};
use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use tokio::sync::watch;

use crate::access::device_token::sha256_hex;
use crate::access::token::random_hex;
use crate::mcp::limits::CallWindows;
use crate::mcp::tool_catalog::read_only_names;
use crate::sync::poison_lock::lock;

const TOKEN_PREFIX: &str = "zmcp_";
const TOKEN_BYTES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpScope {
    pub conversation_id: ConversationId,
    pub run_id: RunId,
    pub project_id: ProjectId,
    /* project switch-off count when minted */
    pub generation: u64,
}

/* parked: its agent is warm; kept until released */
#[derive(Clone, Copy)]
struct Held {
    scope: McpScope,
    parked: bool,
}

#[derive(Default)]
struct Inner {
    /* sha256 of the token; token itself never kept */
    sessions: Mutex<HashMap<String, Held>>,
    generations: Mutex<HashMap<ProjectId, u64>>,
    switched_off: watch::Sender<()>,
    address: OnceLock<SocketAddr>,
    windows: CallWindows,
    /* launches read; mode changes write; none lands mid-launch */
    launch_gate: tokio::sync::RwLock<()>,
    /* one create at a time so caps hold */
    creating: tokio::sync::Mutex<()>,
}

/* memory only: a restart ends every token */
#[derive(Clone, Default)]
pub struct McpSessions {
    inner: Arc<Inner>,
}

impl McpSessions {
    /* listener is up; nothing is minted before this */
    pub fn open(&self, address: SocketAddr) {
        if self.inner.address.set(address).is_err() {
            tracing::warn!("mcp listener address was already set");
        }
    }

    pub fn windows(&self) -> &CallWindows {
        &self.inner.windows
    }

    pub async fn launching(&self) -> tokio::sync::RwLockReadGuard<'_, ()> {
        self.inner.launch_gate.read().await
    }

    pub async fn lowering(&self) -> tokio::sync::RwLockWriteGuard<'_, ()> {
        self.inner.launch_gate.write().await
    }

    pub async fn creating(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.inner.creating.lock().await
    }

    /* read before tools-on check; later switch-off blocks mint */
    pub fn generation(&self, project: ProjectId) -> u64 {
        lock(&self.inner.generations)
            .get(&project)
            .copied()
            .unwrap_or(0)
    }

    /* false after any switch-off since minting */
    pub fn is_current(&self, scope: McpScope) -> bool {
        self.generation(scope.project_id) == scope.generation
    }

    /* wakes on any project's switch-off; waiters recheck own */
    pub fn watch_switch_off(&self) -> watch::Receiver<()> {
        self.inner.switched_off.subscribe()
    }

    /* none: listener closed, or switched off since `seen` */
    pub fn mint(&self, scope: McpScope, seen: u64) -> Result<Option<McpAttach>, String> {
        let Some(address) = self.inner.address.get() else {
            return Ok(None);
        };
        let token = format!("{TOKEN_PREFIX}{}", random_hex(TOKEN_BYTES)?);
        let mut sessions = lock(&self.inner.sessions);

        if self.generation(scope.project_id) != seen {
            return Ok(None);
        }

        sessions.insert(
            sha256_hex(&token),
            Held {
                scope,
                parked: false,
            },
        );
        drop(sessions);

        Ok(Some(McpAttach {
            url: format!("http://127.0.0.1:{}/mcp", address.port()),
            token: McpToken::new(token),
            read_only_tools: read_only_names(),
        }))
    }

    pub fn resolve(&self, presented: &str) -> Option<McpScope> {
        lock(&self.inner.sessions)
            .get(&sha256_hex(presented))
            .map(|held| held.scope)
    }

    /* run ended: its agent can call nothing more */
    pub fn revoke_run(&self, run_id: RunId) {
        lock(&self.inner.sessions).retain(|_, held| held.parked || held.scope.run_id != run_id);
    }

    /* agent stays warm; token outlives the run */
    pub fn park_chat(&self, conversation_id: ConversationId) {
        for held in lock(&self.inner.sessions).values_mut() {
            held.parked |= held.scope.conversation_id == conversation_id;
        }
    }

    /* warm agent gone; its token goes too */
    pub fn revoke_parked(&self, conversation_id: ConversationId) {
        lock(&self.inner.sessions)
            .retain(|_, held| !(held.parked && held.scope.conversation_id == conversation_id));
    }

    /* tools-on turn may only reuse an agent holding a token */
    pub fn has_parked(&self, conversation_id: ConversationId) -> bool {
        lock(&self.inner.sessions)
            .values()
            .any(|held| self.adoptable(held, conversation_id))
    }

    /* before the prompt: stays parked so a cold start revokes it */
    pub fn rebind_parked(&self, conversation_id: ConversationId, run_id: RunId) {
        let mut sessions = lock(&self.inner.sessions);

        for held in sessions
            .values_mut()
            .filter(|held| self.adoptable(held, conversation_id))
        {
            held.scope.run_id = run_id;
        }
    }

    /* reused agent keeps its token; same chat only */
    pub fn adopt_parked(
        &self,
        conversation_id: ConversationId,
        run_id: RunId,
        minted: &str,
    ) -> bool {
        let mut sessions = lock(&self.inner.sessions);
        let found = sessions
            .values_mut()
            .find(|held| self.adoptable(held, conversation_id));
        let Some(held) = found else {
            return false;
        };

        held.scope.run_id = run_id;
        held.parked = false;
        sessions.remove(&sha256_hex(minted));

        true
    }

    fn adoptable(&self, held: &Held, conversation_id: ConversationId) -> bool {
        held.parked && held.scope.conversation_id == conversation_id && self.is_current(held.scope)
    }

    /* bumped under token lock; no mint slips between */
    pub fn revoke_project(&self, project_id: ProjectId) {
        let mut sessions = lock(&self.inner.sessions);

        *lock(&self.inner.generations).entry(project_id).or_insert(0) += 1;
        sessions.retain(|_, held| held.scope.project_id != project_id);
        drop(sessions);
        self.inner.switched_off.send_replace(());
    }

    pub fn revoke_chat(&self, conversation_id: ConversationId) {
        lock(&self.inner.sessions).retain(|_, held| held.scope.conversation_id != conversation_id);
    }

    #[cfg(test)]
    pub fn live_tokens(&self) -> usize {
        lock(&self.inner.sessions).len()
    }
}

#[cfg(test)]
#[path = "mcp-sessions-park-tests.rs"]
mod park_tests;
#[cfg(test)]
#[path = "mcp-sessions-tests.rs"]
mod tests;
