use std::sync::{Arc, PoisonError};

use zenro_contract::event::{Event, EventEnvelope};
use zenro_contract::usage_limits::{AgentLimits, LimitsSource, UsageLimits};

use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::inbox::inbox_steps::steps_of;
use crate::session::session_core::Session;
use crate::stream::stream_source::StreamEvents;

/* high-rate deltas never change a card */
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

/* the list does not move for these */
fn leaves_list_alone(event: &Event) -> bool {
    matches!(
        event,
        Event::CheckpointCaptured(_)
            | Event::FileSaved(_)
            | Event::McpToolCalled(_)
            | Event::GitProgress(_)
            | Event::PrUpdated(_)
            | Event::MessageBookmarked { .. }
            | Event::RunNativeTurn { .. }
    )
}

fn fold_limits(agents: &mut Vec<AgentLimits>, limits: &UsageLimits) {
    /* the island follows the Default account */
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
    pub fn apply_event(self: &Arc<Self>, envelope: EventEnvelope) {
        if let Some(cursor) = self
            .cursor
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            cursor.seq = cursor.seq.max(envelope.seq);
        }

        match &envelope.event {
            event if is_delta(event) || leaves_list_alone(event) => {}
            Event::RunTodos(plan) => {
                let Some(chat) = envelope.conversation_id else {
                    return;
                };

                self.lock()
                    .facts
                    .steps
                    .insert(chat.to_string(), steps_of(&plan.items));
                self.touch();
            }
            Event::RunApprovalResolved { approval_id, .. } => {
                self.lock().confirmed.remove(&approval_id.to_string());
                self.request_refresh(250);
            }
            Event::UsageLimitsObserved(limits) => {
                fold_limits(&mut self.lock().agents, limits);
                self.notifier.notify(ChangeScope::Usage);
            }
            _ => self.request_refresh(250),
        }
    }
}

/* the session's side of the stream loop */
pub struct LiveEvents(pub Arc<Session>);

impl StreamEvents for LiveEvents {
    fn on_connection(&self, state: ConnectionState) {
        self.0.set_connection(state);
    }

    fn on_event(&self, envelope: EventEnvelope) {
        self.0.apply_event(envelope);
    }

    fn on_unknown_event(&self) {
        self.0.lock().server_newer = true;
        self.0.touch();
    }

    fn on_resync(&self, reason: &str) {
        tracing::info!(reason, "stream resync");
    }

    fn on_unauthorized(&self) {
        self.0.unpaired();
    }
}
