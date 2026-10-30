use std::collections::HashMap;
use std::sync::Arc;

use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::terminal::{EndReason, TerminalEnd, TerminalInfo};

use crate::op_error::OpError;
use crate::process::marker::read_start_marker_async;
use crate::sync::poison_lock::lock;
use crate::terminal::groups::{forget_group, record_group};
use crate::terminal::registry::{CLOSE_WAIT, Terminals};
use crate::terminal::session::{Running, Session, supervise};

/* ended shells kept per chat; the oldest is dropped */
const MAX_ENDED_PER_CHAT: usize = 8;

type Recorded = Option<(u32, String)>;

impl Terminals {
    pub(super) fn launch_supervisor(
        &self,
        session: Arc<Session>,
        running: Running,
        recorded: (u32, String),
    ) {
        let terminals = self.clone();
        let shutdown = self.inner.shutdown.clone();
        let task = tokio::spawn(async move {
            let end = supervise(running, shutdown).await;

            terminals.finish(&session, end, recorded).await;
        });
        let mut tasks = lock(&self.inner.tasks);

        tasks.retain(|task| !task.is_finished());
        tasks.push(task);
    }

    /* None: crash cleanup cannot find this shell, so it must not run */
    pub(super) async fn remember_group(&self, session: &Session) -> Recorded {
        let group = session.group();
        let Ok(Some(marker)) = read_start_marker_async(group).await else {
            tracing::warn!(terminal_id = %session.id, group, "terminal group marker unreadable");

            return None;
        };
        let stored = marker.clone();
        let saved = self
            .inner
            .store
            .write(move |tx| record_group(tx, group, &stored))
            .await;

        match saved {
            Ok(()) => Some((group, marker)),
            Err(error) => {
                tracing::warn!(terminal_id = %session.id, %error, "terminal group not recorded");

                None
            }
        }
    }

    async fn finish(&self, session: &Session, end: TerminalEnd, recorded: (u32, String)) {
        let (group, marker) = recorded;

        if let Err(error) = self
            .inner
            .store
            .write(move |tx| forget_group(tx, group, &marker))
            .await
        {
            tracing::warn!(terminal_id = %session.id, %error, "terminal group row kept");
        }

        let mut state = lock(&self.inner.state);

        state.live.remove(&session.id);

        if keeps_a_tab(end.reason) {
            state.ended.insert(session.id, session.info());
            trim_ended(&mut state.ended, session.conversation);
        }

        tracing::info!(
            terminal_id = %session.id,
            conversation_id = %session.conversation,
            owner = %session.owner,
            reason = ?end.reason,
            exit_code = ?end.exit_code,
            "terminal ended"
        );
    }

    /* archiving a chat ends its shells and forgets its ended ones */
    pub async fn end_chat(&self, conversation: ConversationId) -> Result<(), OpError> {
        let waiting = {
            let mut state = lock(&self.inner.state);

            state
                .ended
                .retain(|_, info| info.conversation_id != conversation);

            state
                .live
                .values()
                .filter(|session| session.conversation == conversation)
                .map(|session| {
                    session.request_end(EndReason::ChatArchived);

                    session.shared.ended.subscribe()
                })
                .collect::<Vec<_>>()
        };

        tokio::time::timeout(CLOSE_WAIT, async move {
            for mut ended in waiting {
                ended.wait_for(|end| end.is_some()).await.map_err(|error| {
                    OpError::Persistence(format!("terminal end unconfirmed: {error}"))
                })?;
            }

            Ok(())
        })
        .await
        .map_err(|_| OpError::Persistence("terminal end timed out".into()))?
    }

    /* every shell is asked to end; wait until each is gone */
    pub async fn drain(&self) {
        for session in lock(&self.inner.state).live.values() {
            session.request_end(EndReason::ServerStopped);
        }

        loop {
            let tasks = std::mem::take(&mut *lock(&self.inner.tasks));

            if tasks.is_empty() {
                return;
            }

            for task in tasks {
                if let Err(error) = task.await {
                    tracing::error!(%error, "terminal task failed during shutdown");
                }
            }
        }
    }
}

/* only a shell that ended by itself or idle leaves a tab to read */
fn keeps_a_tab(reason: EndReason) -> bool {
    matches!(reason, EndReason::Exited | EndReason::Idle)
}

fn trim_ended(ended: &mut HashMap<TerminalId, TerminalInfo>, conversation: ConversationId) {
    let mut mine: Vec<_> = ended
        .values()
        .filter(|info| info.conversation_id == conversation)
        .map(|info| (info.started_at.clone(), info.terminal_id))
        .collect();

    if mine.len() <= MAX_ENDED_PER_CHAT {
        return;
    }

    mine.sort();

    for (_, id) in mine.iter().take(mine.len() - MAX_ENDED_PER_CHAT) {
        ended.remove(id);
    }
}
