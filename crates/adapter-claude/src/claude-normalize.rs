use std::collections::HashSet;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::CompactTrigger;
use markhor_contract::ids::NativeSessionId;

use crate::content::{assistant_block, tool_results};
use crate::context_window::ContextTrack;
use crate::control::ControlRequestBody;
use crate::ending::TurnEnd;
use crate::launch::SUBAGENT_TOOLS;
use crate::rate_limit::{observed_limits, rejected_reset};
use crate::result_class::{Signals, result_end};
use crate::subagent_tasks::SubagentTasks;
use crate::task_list_fill::TaskListFill;
use crate::task_store::TaskStore;
use crate::usage::turn_usage;
use crate::wire::{Frame, MessageFrame, ResultFrame};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Result(TurnEnd),
    Reject(TurnEnd),
}

#[derive(Debug, Default)]
pub struct Normalized {
    pub events: Vec<AdapterEvent>,
    pub stop: Option<Stop>,
}

impl Normalized {
    fn events(events: Vec<AdapterEvent>) -> Self {
        Self { events, stop: None }
    }
}

#[path = "normalize-stream.rs"]
mod stream;
#[path = "normalize-system.rs"]
mod system;

pub struct Normalizer {
    expected_session: String,
    saw_init: bool,
    model: Option<String>,
    streamed_messages: HashSet<String>,
    assistant_error: Option<String>,
    rejected_reset: Option<String>,
    spawned: bool,
    compact_trigger: CompactTrigger,
    context: ContextTrack,
    subagent_tasks: SubagentTasks,
    task_lists: TaskListFill,
}

impl Normalizer {
    pub fn new(expected_session: &NativeSessionId) -> Self {
        Self {
            expected_session: expected_session.0.clone(),
            saw_init: false,
            model: None,
            streamed_messages: HashSet::new(),
            assistant_error: None,
            rejected_reset: None,
            spawned: false,
            compact_trigger: CompactTrigger::Auto,
            context: ContextTrack::default(),
            subagent_tasks: SubagentTasks::default(),
            task_lists: TaskListFill::default(),
        }
    }

    pub fn compact_trigger(mut self, trigger: CompactTrigger) -> Self {
        self.compact_trigger = trigger;

        self
    }

    pub fn set_compact_trigger(&mut self, trigger: CompactTrigger) {
        self.compact_trigger = trigger;
    }

    pub fn with_task_store(mut self, store: TaskStore) -> Self {
        self.task_lists = TaskListFill::new(store);

        self
    }

    pub fn approval_origin(&self, request: &ControlRequestBody) -> Option<String> {
        self.subagent_tasks
            .origin(&request.tool_use_id, &request.agent_id)
    }

    /* a process's turns share one sub-agent map */
    pub fn adopt_subagents(&mut self, tasks: SubagentTasks) {
        self.subagent_tasks = tasks;
    }

    pub fn take_subagents(&mut self) -> SubagentTasks {
        std::mem::take(&mut self.subagent_tasks)
    }

    pub fn saw_init(&self) -> bool {
        self.saw_init
    }

    pub fn frame(&mut self, frame: Frame, interrupted: bool) -> Normalized {
        match frame {
            Frame::System(system) => self.system(system),
            Frame::StreamEvent(stream) => Normalized::events(self.stream_event(stream)),
            Frame::Assistant(message) => {
                let events = self.assistant(message);

                Normalized::events(self.task_lists.apply(events))
            }
            Frame::User(message) => {
                let events = match message.parent_tool_use_id.is_some() {
                    true => self.subagent_tasks.results(&message),
                    false => tool_results(message),
                };

                Normalized::events(self.task_lists.apply(events))
            }
            Frame::Result(result) => self.result(result, interrupted),
            Frame::ControlRequest(_) | Frame::ControlResponse(_) | Frame::Lifecycle(_) => {
                Normalized::default()
            }
            Frame::RateLimit(frame) => {
                self.rejected_reset = rejected_reset(&frame).or(self.rejected_reset.take());

                Normalized::events(
                    observed_limits(&frame)
                        .map(AdapterEvent::LimitsObserved)
                        .into_iter()
                        .collect(),
                )
            }
            Frame::UnreadableResult => Normalized {
                events: Vec::new(),
                stop: Some(Stop::Result(TurnEnd::new(
                    TurnEndStatus::Failed,
                    Some("Claude sent an unreadable result".to_owned()),
                ))),
            },
            Frame::Other(kind) => {
                tracing::debug!(%kind, "ignored unknown claude frame");

                Normalized::default()
            }
        }
    }

    fn assistant(&mut self, message: MessageFrame) -> Vec<AdapterEvent> {
        if message.parent_tool_use_id.is_some() {
            return self.subagent_tasks.calls(&message);
        }

        self.context.called(message.message.usage.as_ref());

        let errored = message.error.is_some();

        if let Some(code) = &message.error {
            self.assistant_error = Some(code.clone());
        }

        let streamed = message
            .message
            .id
            .as_ref()
            .is_some_and(|id| self.streamed_messages.contains(id));

        let events: Vec<AdapterEvent> = message
            .message
            .blocks()
            .into_iter()
            .filter_map(|block| assistant_block(block, streamed))
            /* the end notice carries the error text */
            .filter(|event| !(errored && matches!(event, AdapterEvent::TextDelta(_))))
            .collect();

        self.spawned |= events.iter().any(spawns_subagent);

        events
    }

    fn result(&mut self, result: ResultFrame, interrupted: bool) -> Normalized {
        let usage = AdapterEvent::Usage(turn_usage(&result, self.spawned));

        let code = self.assistant_error.take();
        let signals = Signals {
            assistant_code: code.as_deref(),
            rejected_reset: self.rejected_reset.as_deref(),
        };
        let end = match interrupted {
            true => TurnEnd::new(TurnEndStatus::Interrupted, None),
            false => result_end(&result, &signals),
        };

        Normalized {
            events: [Some(usage), self.context.finish(&result)]
                .into_iter()
                .flatten()
                .collect(),
            stop: Some(Stop::Result(end)),
        }
    }
}

fn spawns_subagent(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::ToolCall { name, .. } if SUBAGENT_TOOLS.contains(&name.as_str()))
}
