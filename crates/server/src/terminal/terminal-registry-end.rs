use std::collections::HashMap;
use std::sync::Arc;

use zenro_contract::ids::{ConversationId, TerminalId};
use zenro_contract::terminal::{EndReason, TerminalEnd, TerminalInfo};

use crate::process::marker::read_start_marker;
use crate::sync::poison_lock::lock;
use crate::terminal::groups::{forget_group, record_group};
use crate::terminal::registry::Terminals;
use crate::terminal::session::{Running, Session, supervise};

/* ended shells kept per chat; the oldest is dropped */
const MAX_ENDED_PER_CHAT: usize = 8;

type Recorded = Option<(u32, String)>;

impl Terminals {
    pub(super) fn launch_supervisor(&self, session: Arc<Session>, running: Running) {
        let terminals = self.clone();
        let shutdown = self.inner.shutdown.clone();
        let task = tokio::spawn(async move {
            let (recorded, end) = tokio::join!(
                terminals.remember_group(&session),
                supervise(running, shutdown)
            );

            terminals.finish(&session, end, recorded).await;
        });
        let mut tasks = lock(&self.inner.tasks);

        tasks.retain(|task| !task.is_finished());
        tasks.push(task);
    }

    /* a failure only loses crash cleanup */
    async fn remember_group(&self, session: &Session) -> Recorded {
        let group = session.group();
        let marker = tokio::task::spawn_blocking(move || read_start_marker(group)).await;
        let Ok(Ok(Some(marker))) = marker else {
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

    async fn finish(&self, session: &Session, end: TerminalEnd, recorded: Recorded) {
        if let Some((group, marker)) = recorded
            && let Err(error) = self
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
    pub fn end_chat(&self, conversation: ConversationId) {
        let mut state = lock(&self.inner.state);

        state
            .ended
            .retain(|_, info| info.conversation_id != conversation);

        for session in state.live.values() {
            if session.conversation == conversation {
                session.request_end(EndReason::ChatArchived);
            }
        }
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
