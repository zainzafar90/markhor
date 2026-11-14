use std::sync::Arc;

use markhor_contract::background_task::BackgroundTasksUpdate;
use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::usage_limits::{AgentLimits, LimitsSource, UsageLimits};

use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::inbox::inbox_background::LiveTasks;
use crate::inbox::inbox_steps::steps_of;
use crate::session::session_core::Session;
use crate::stream::stream_source::{Resync, StreamEvents};

fn is_delta(event: &Event) -> bool {
    matches!(
        event,
        Event::RunText { .. }
            | Event::RunReasoning { .. }
            | Event::RunUsage(_)
            | Event::RunToolCall(_)
            | Event::RunToolResult(_)
    )
}

fn leaves_list_alone(event: &Event) -> bool {
    matches!(
        event,
        Event::CheckpointCaptured(_)
            | Event::FileSaved(_)
            | Event::McpToolCalled(_)
            | Event::ProjectAgentToolsChanged(_)
            | Event::GitProgress(_)
            | Event::PrUpdated(_)
            | Event::MessageBookmarked { .. }
            | Event::RunNativeTurn { .. }
            | Event::RunCommandsChanged {}
            | Event::AccountsChanged {}
    )
}

fn fold_limits(agents: &mut Vec<AgentLimits>, limits: &UsageLimits) {
    if limits.account_id.is_some() {
        return;
    }

    match agents
        .iter_mut()
        .find(|agent| agent.harness == limits.harness)
    {
        Some(agent) => agent.latest = Some(limits.clone()),
        None => agents.push(AgentLimits {
            harness: limits.harness,
            latest: Some(limits.clone()),
            source: LimitsSource::Reported,
        }),
    }
}

impl Session {
    pub fn apply_background_tasks(self: &Arc<Self>, epoch: u64, update: BackgroundTasksUpdate) {
        let chat = update.conversation_id.to_string();
        let live = LiveTasks::from(update);
        let applied = self.mutate_if(epoch, |state| {
            /* an emptied list drops the entry */
            if live.tasks.is_empty() && !live.awake {
                state.facts.tasks.remove(&chat);
            } else {
                state.facts.tasks.insert(chat, live);
            }
        });

        if applied.is_some() {
            self.touch();
        }
    }

    pub fn apply_event(self: &Arc<Self>, epoch: u64, envelope: EventEnvelope) {
        let moved = self.mutate_if(epoch, |state| {
            if let Some(cursor) = state.cursor.as_mut() {
                cursor.seq = cursor.seq.max(envelope.seq);
            }
        });

        if moved.is_none() {
            return;
        }

        self.forward_event(&envelope);

        match &envelope.event {
            event if is_delta(event) || leaves_list_alone(event) => {}
            Event::RunTodos(plan) => {
                let Some(chat) = envelope.conversation_id else {
                    return;
                };
                let steps = steps_of(&plan.items);

                let applied = self.mutate_if(epoch, |state| {
                    state.facts.steps.insert(chat.to_string(), steps);
                    state.revision += 1;
                });

                if applied.is_some() {
                    self.notifier.notify(ChangeScope::Inbox);
                }
            }
            Event::RunApprovalResolved { approval_id, .. } => {
                let applied = self.mutate_if(epoch, |state| {
                    state.confirmed.remove(&approval_id.to_string());
                });

                if applied.is_some() {
                    self.request_refresh(250);
                }
            }
            Event::UsageLimitsObserved(limits) => {
                let applied = self.mutate_if(epoch, |state| fold_limits(&mut state.agents, limits));

                if applied.is_some() {
                    self.notifier.notify(ChangeScope::Usage);
                }
            }
            _ => self.request_refresh(250),
        }
    }
}

/* only an open clears Offline */
fn keeps_offline(current: ConnectionState, next: ConnectionState) -> bool {
    current == ConnectionState::Offline && next == ConnectionState::Reconnecting
}

pub struct LiveEvents(pub Arc<Session>, pub u64);

impl StreamEvents for LiveEvents {
    fn on_connection(&self, state: ConnectionState) {
        let current = self.0.lock().connection;

        if !keeps_offline(current, state) {
            self.0.set_connection_if(Some(self.1), state);
        }

        if state == ConnectionState::Connected && self.0.lock().epoch == self.1 {
            self.0.reopen_stalled();
            self.0.wake_delivery();
        }
    }

    fn on_event(&self, envelope: EventEnvelope) {
        self.0.apply_event(self.1, envelope);
    }

    fn on_clone_progress(&self, progress: CloneProgress) {
        self.0.apply_clone_progress(progress);
    }

    fn on_background_tasks(&self, update: BackgroundTasksUpdate) {
        self.0.apply_background_tasks(self.1, update);
    }

    fn on_unknown_event(&self) {
        let applied = self.0.mutate_if(self.1, |state| {
            state.server_newer = true;
            state.revision += 1;
        });

        if applied.is_some() {
            self.0.notifier.notify(ChangeScope::Inbox);
        }
    }

    fn on_resync(&self, why: Resync) {
        self.0.mutate_if(self.1, |state| state.invalidate_link());
        tracing::info!(?why, "stream resync");
    }

    fn on_unauthorized(&self) {
        self.0.unpaired_if(self.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_connection_clears_offline() {
        use ConnectionState::{Connected, Offline, Reconnecting};

        assert!(keeps_offline(Offline, Reconnecting));
        assert!(!keeps_offline(Offline, Connected));
        assert!(!keeps_offline(Connected, Reconnecting));
        assert!(!keeps_offline(Reconnecting, Offline));
    }
}
