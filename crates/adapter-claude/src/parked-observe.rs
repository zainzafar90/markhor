use markhor_contract::adapter::{AdapterNote, AdapterNotes};
use markhor_contract::background_task::BackgroundTask;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::ParkedStep;
use markhor_contract::subagent_update::SubagentUpdate;

use crate::agent_process::Carry;
use crate::drive::is_plan_tool;
use crate::parked_burst::step_notes;
use crate::parked_roster::roster_of;
use crate::parked_wakeup::{now_ms, track_wakeup};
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
    pub steps: Vec<ParkedStep>,
    pub burst: Option<RunId>,
    pub subagents: Vec<SubagentUpdate>,
    pub tasks: Option<Vec<BackgroundTask>>,
    pub awake: Option<bool>,
    /* Some: the due time changed; None inside: cleared */
    pub wakeup: Option<Option<u64>>,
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
        let calls = step_notes(conversation_id, observed.burst, observed.steps);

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

        if let Some(due_ms) = observed.wakeup {
            self.tell_wakeup(due_ms).await;
        }
    }
}

/* lifecycle and tasks; true: new snapshot */
pub fn track(carry: &mut Carry, frame: &Frame) -> bool {
    match frame {
        Frame::Assistant(message) => {
            let blocks = message.message.blocks();

            carry.plan_drifted |= blocks
                .iter()
                .any(|block| block.kind == "tool_use" && is_plan_tool(&block.name));
            track_wakeup(carry, frame, &blocks, now_ms());
        }
        Frame::User(message) => {
            if !carry.wakeup_calls.is_empty() {
                track_wakeup(carry, frame, &message.message.blocks(), now_ms());
            }
        }
        Frame::System(system) if system.subtype == "init" => {
            track_wakeup(carry, frame, &[], now_ms());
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
    let was_due = carry.wakeup_due;
    let snapshot = track(carry, &frame);
    let mut observed = observe_frame(carry, line, frame);

    if carry.wake_open && !was_open {
        carry.burst.start();
    }

    if was_open && !carry.wake_open {
        observed.steps.extend(carry.burst.interrupt());
    }

    observed.burst = carry.burst.id;
    observed.awake = (carry.wake_open != was_open).then_some(carry.wake_open);
    observed.tasks = snapshot.then(|| carry.roster.clone());
    observed.wakeup = (carry.wakeup_due != was_due).then_some(carry.wakeup_due);
    carry.wakeup_told = carry.wakeup_due;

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

            return Observed {
                reply: (!text.trim().is_empty()).then_some(text),
                steps: carry.burst.calls(&message),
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

            tracing::info!(?results, "claude tool results while parked");
            carry.wake_open = true;

            return Observed {
                steps: carry.burst.results(&message),
                ..Observed::default()
            };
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
