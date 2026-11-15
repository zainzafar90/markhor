use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::CompactTrigger;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use markhor_contract::run_end::RunNotice;
use serde_json::Value;

use super::{Normalized, Normalizer, Stop};
use crate::ending::TurnEnd;
use crate::wire::SystemFrame;

impl Normalizer {
    /* a reused process: its init came turns ago */
    pub fn resume(&mut self, model: &str) {
        self.saw_init = true;
        self.model = Some(model.to_owned());
        self.context.started(model);
    }

    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    pub(super) fn system(&mut self, system: SystemFrame) -> Normalized {
        if system.subtype == "compact_boundary" {
            return Normalized::events(self.context.compacted(&system));
        }

        if system.is_compacting() {
            let trigger = CompactTrigger::of_command(self.manual_compact);

            return Normalized::events(vec![AdapterEvent::Compacting(trigger)]);
        }

        if system.is_api_retry() {
            return Normalized::events(vec![retry_notice(&system)]);
        }

        if system.subtype.starts_with("task_") {
            return Normalized::events(self.subagent_tasks.lifecycle(&system));
        }

        if system.subtype != "init" || self.saw_init {
            return Normalized::default();
        }

        self.saw_init = true;
        self.model = Some(system.model.clone());
        self.context.started(&system.model);

        if system.session_id != self.expected_session {
            let error = format!(
                "session id mismatch: expected {}, got {}",
                self.expected_session, system.session_id
            );

            return Normalized {
                events: Vec::new(),
                stop: Some(Stop::Reject(TurnEnd::new(
                    TurnEndStatus::Failed,
                    Some(error),
                ))),
            };
        }

        let servers = system.mcp_servers.iter().filter_map(mcp_state).collect();

        Normalized::events(vec![
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(system.session_id),
                model: system.model,
            },
            AdapterEvent::McpSnapshot(servers),
        ])
    }
}

/* an entry without a name says nothing */
fn mcp_state(entry: &Value) -> Option<McpServerState> {
    let name = entry.get("name")?.as_str()?;
    let status = entry.get("status").and_then(Value::as_str).unwrap_or("");

    Some(McpServerState {
        name: name.to_owned(),
        state: McpConnection::from_agent_text(status),
    })
}

fn retry_notice(system: &SystemFrame) -> AdapterEvent {
    let text = match (system.attempt, system.max_retries) {
        (Some(attempt), Some(max)) => {
            format!("Retrying the request, attempt {attempt} of {max}")
        }
        _ => "Retrying the request".to_owned(),
    };

    AdapterEvent::Notice(RunNotice::retrying(text))
}
