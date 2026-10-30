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

/* what one agent process may touch: its own chat and project */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpScope {
    pub conversation_id: ConversationId,
    pub run_id: RunId,
    pub project_id: ProjectId,
    /* the project's switch-off count when this token was minted */
    pub generation: u64,
}

#[derive(Default)]
struct Inner {
    /* sha256 of the token; the token itself is never kept */
    sessions: Mutex<HashMap<String, McpScope>>,
    /* per project, how many times its tools were switched off */
    generations: Mutex<HashMap<ProjectId, u64>>,
    switched_off: watch::Sender<()>,
    address: OnceLock<SocketAddr>,
    windows: CallWindows,
    /* launches read it; a change of any chat's mode writes it, so none lands mid-launch */
    launch_gate: tokio::sync::RwLock<()>,
    /* one create at a time: caps are checked before and after */
    creating: tokio::sync::Mutex<()>,
}

/* memory only: a restart ends every token */
#[derive(Clone, Default)]
pub struct McpSessions {
    inner: Arc<Inner>,
}

impl McpSessions {
    /* the listener is up; before this nothing is minted */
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

    /* read before checking that tools are on; mint refuses if a switch-off came after */
    pub fn generation(&self, project: ProjectId) -> u64 {
        lock(&self.inner.generations)
            .get(&project)
            .copied()
            .unwrap_or(0)
    }

    /* false once the project was switched off after this token was minted, on again or not */
    pub fn is_current(&self, scope: McpScope) -> bool {
        self.generation(scope.project_id) == scope.generation
    }

    /* wakes on any project's switch-off; waiters recheck their own */
    pub fn watch_switch_off(&self) -> watch::Receiver<()> {
        self.inner.switched_off.subscribe()
    }

    /* none: the listener is not open or this project's tools went off since `seen` */
    pub fn mint(&self, scope: McpScope, seen: u64) -> Result<Option<McpAttach>, String> {
        let Some(address) = self.inner.address.get() else {
            return Ok(None);
        };
        let token = format!("{TOKEN_PREFIX}{}", random_hex(TOKEN_BYTES)?);
        let mut sessions = lock(&self.inner.sessions);

        if self.generation(scope.project_id) != seen {
            return Ok(None);
        }

        sessions.insert(sha256_hex(&token), scope);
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
            .copied()
    }

    /* the run ended: its agent can call nothing more */
    pub fn revoke_run(&self, run_id: RunId) {
        lock(&self.inner.sessions).retain(|_, scope| scope.run_id != run_id);
    }

    /* counted under the token lock, so no mint slips between check and insert */
    pub fn revoke_project(&self, project_id: ProjectId) {
        let mut sessions = lock(&self.inner.sessions);

        *lock(&self.inner.generations).entry(project_id).or_insert(0) += 1;
        sessions.retain(|_, scope| scope.project_id != project_id);
        drop(sessions);
        self.inner.switched_off.send_replace(());
    }

    pub fn revoke_chat(&self, conversation_id: ConversationId) {
        lock(&self.inner.sessions).retain(|_, scope| scope.conversation_id != conversation_id);
    }

    #[cfg(test)]
    pub fn live_tokens(&self) -> usize {
        lock(&self.inner.sessions).len()
    }
}

#[cfg(test)]
#[path = "mcp-sessions-tests.rs"]
mod tests;
