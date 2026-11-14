use markhor_contract::adapter::{AdapterNote, AdapterNotes};
use markhor_contract::background_task::BackgroundTask;
use markhor_contract::ids::ConversationId;
use markhor_contract::subagent_update::SubagentUpdate;

use crate::agent_process::Carry;
use crate::drive::is_plan_tool;
use crate::parked_roster::roster_of;
use crate::parked_tool_text::parked_tool_text;
use crate::subagent_tasks::SubagentTasks;
use crate::wire::{Frame, parse_frame};

/* where a parked agent's own replies go */
pub struct WakeReplies {
    pub conversation_id: ConversationId,
    pub notes: Option<AdapterNotes>,
}

/* what one parked frame showed */
#[derive(Debug, Default)]
pub struct Observed {
    pub reply: Option<String>,
    pub tools: Vec<String>,
    pub subagents: Vec<SubagentUpdate>,
    /* a new snapshot of the background tasks */
    pub tasks: Option<Vec<BackgroundTask>>,
    /* the agent began or ended acting on its own */
    pub awake: Option<bool>,
}

impl WakeReplies {
    pub async fn send(&self, observed: Observed) {
        let Some(notes) = &self.notes else {
            return;
        };
        let conversation_id = self.conversation_id;
        let replies = observed
            .reply
            .into_iter()
            .map(|text| AdapterNote::ParkedReply {
                conversation_id,
                text,
            });
        let calls = observed
            .tools
            .into_iter()
            .map(|text| AdapterNote::ParkedToolCall {
                conversation_id,
                text,
            });

        let children = observed
            .subagents
            .into_iter()
            .map(|update| AdapterNote::ParkedSubagent {
                conversation_id,
                update,
            });

        for note in replies.chain(calls).chain(children) {
            if notes.send(note).await.is_err() {
                tracing::warn!(%conversation_id, "parked note had no listener");
            }
        }

        if let Some(awake) = observed.awake {
            self.tell_awake(awake).await;
        }

        if let Some(tasks) = observed.tasks {
            self.tell_tasks(tasks).await;
        }
    }
}

/* lifecycle and background tasks, any time; true: a new task snapshot */
pub fn track(carry: &mut Carry, frame: &Frame) -> bool {
    match frame {
        Frame::Assistant(message) => {
            let blocks = message.message.blocks();

            carry.plan_drifted |= blocks
                .iter()
                .any(|block| block.kind == "tool_use" && is_plan_tool(&block.name));
        }
        Frame::Lifecycle(_) => carry.reports_lifecycle = true,
        Frame::System(system) if system.subtype == "background_tasks_changed" => {
            carry.roster = roster_of(system.tasks.as_deref().unwrap_or_default());

            return true;
        }
        _ => {}
    }

    false
}

/* remembers turns and asks; returns shown text */
pub fn observe_parked(carry: &mut Carry, line: &str) -> Observed {
    let Ok(frame) = parse_frame(line) else {
        return Observed::default();
    };
    let was_open = carry.wake_open;
    let snapshot = track(carry, &frame);
    let mut observed = observe_frame(carry, line, frame);

    observed.awake = (carry.wake_open != was_open).then_some(carry.wake_open);
    observed.tasks = snapshot.then(|| carry.roster.clone());

    observed
}

fn observe_frame(carry: &mut Carry, line: &str, frame: Frame) -> Observed {
    match frame {
        Frame::ControlRequest(_) => carry.held.push(line.to_owned()),
        Frame::Result(_) => carry.wake_open = false,
        Frame::System(system) if system.subtype == "init" => carry.wake_open = true,
        Frame::Assistant(message) => {
            let blocks = message.message.blocks();
            let kinds: Vec<&str> = blocks.iter().map(|block| block.kind.as_str()).collect();
            let tools: Vec<&str> = blocks
                .iter()
                .filter(|block| block.kind == "tool_use")
                .map(|block| block.name.as_str())
                .collect();

            let text: String = blocks
                .iter()
                .filter(|block| block.kind == "text")
                .map(|block| block.text.as_str())
                .collect();

            /* ids only; content may hold secrets */
            tracing::info!(uuid = ?message.uuid, message_id = ?message.message.id, ?kinds,
                ?tools, "claude output while parked");
            carry.wake_open = true;

            let tools = blocks
                .iter()
                .filter(|block| block.kind == "tool_use")
                .map(|block| parked_tool_text(&block.name, &block.input))
                .collect();

            return Observed {
                reply: (!text.trim().is_empty()).then_some(text),
                tools,
                ..Observed::default()
            };
        }
        Frame::User(message) => {
            let results: Vec<String> = message
                .message
                .blocks()
                .into_iter()
                .filter(|block| block.kind == "tool_result")
                .map(|block| block.tool_use_id)
                .collect();

            tracing::info!(?results, "claude user frame while parked is not shown");
            carry.wake_open = true;
        }
        Frame::StreamEvent(_) => carry.wake_open = true,
        Frame::System(system) => {
            return Observed {
                subagents: SubagentTasks::parked(&system).into_iter().collect(),
                ..Observed::default()
            };
        }
        _ => {}
    }

    Observed::default()
}

#[cfg(test)]
#[path = "parked-output-tests.rs"]
mod tests;
