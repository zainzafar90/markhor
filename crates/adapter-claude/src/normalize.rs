use std::collections::HashSet;

use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::NativeSessionId;

use crate::content::{assistant_block, tool_results};
use crate::context_window::ContextTrack;
use crate::ending::TurnEnd;
use crate::failure::{assistant_error_text, result_error_text, result_failed};
use crate::launch::SUBAGENT_TOOLS;
use crate::rate_limit::observed_limits;
use crate::usage::turn_usage;
use crate::wire::{Frame, MessageFrame, ResultFrame, StreamEventFrame, SystemFrame};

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

pub struct Normalizer {
    expected_session: String,
    saw_init: bool,
    streamed_messages: HashSet<String>,
    assistant_error: Option<String>,
    spawned: bool,
    context: ContextTrack,
}

impl Normalizer {
    pub fn new(expected_session: &NativeSessionId) -> Self {
        Self {
            expected_session: expected_session.0.clone(),
            saw_init: false,
            streamed_messages: HashSet::new(),
            assistant_error: None,
            spawned: false,
            context: ContextTrack::default(),
        }
    }

    pub fn saw_init(&self) -> bool {
        self.saw_init
    }

    pub fn frame(&mut self, frame: Frame, interrupted: bool) -> Normalized {
        match frame {
            Frame::System(system) => self.system(system),
            Frame::StreamEvent(stream) => Normalized::events(self.stream_event(stream)),
            Frame::Assistant(message) => Normalized::events(self.assistant(message)),
            Frame::User(message) => Normalized::events(tool_results(message)),
            Frame::Result(result) => self.result(result, interrupted),
            Frame::ControlRequest(_) => Normalized::default(),
            Frame::RateLimit(frame) => Normalized::events(
                observed_limits(&frame)
                    .map(AdapterEvent::LimitsObserved)
                    .into_iter()
                    .collect(),
            ),
            Frame::Other(kind) => {
                tracing::debug!(%kind, "ignored unknown claude frame");

                Normalized::default()
            }
        }
    }

    fn system(&mut self, system: SystemFrame) -> Normalized {
        if system.subtype == "compact_boundary" {
            return Normalized::events(self.context.compacted(&system));
        }

        if system.subtype != "init" || self.saw_init {
            return Normalized::default();
        }

        self.saw_init = true;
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

        Normalized::events(vec![AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(system.session_id),
            model: system.model,
        }])
    }

    fn stream_event(&mut self, stream: StreamEventFrame) -> Vec<AdapterEvent> {
        if stream.parent_tool_use_id.is_some() {
            return Vec::new();
        }

        let event = stream.event;

        if event.kind == "message_start" {
            if let Some(id) = event.message.id {
                self.streamed_messages.insert(id);
            }

            return Vec::new();
        }

        if event.kind != "content_block_delta" {
            return Vec::new();
        }

        match event.delta.kind.as_str() {
            "text_delta" if !event.delta.text.is_empty() => {
                vec![AdapterEvent::TextDelta(event.delta.text)]
            }
            "thinking_delta" if !event.delta.thinking.is_empty() => {
                vec![AdapterEvent::ReasoningDelta(event.delta.thinking)]
            }
            _ => Vec::new(),
        }
    }

    fn assistant(&mut self, message: MessageFrame) -> Vec<AdapterEvent> {
        if message.parent_tool_use_id.is_some() {
            return Vec::new();
        }

        self.context.called(message.message.usage.as_ref());

        if let Some(code) = &message.error {
            self.assistant_error = Some(assistant_error_text(code));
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
            .collect();

        self.spawned |= events.iter().any(spawns_subagent);

        events
    }

    fn result(&mut self, result: ResultFrame, interrupted: bool) -> Normalized {
        let usage = AdapterEvent::Usage(turn_usage(&result, self.spawned));

        let end = if interrupted {
            TurnEnd::new(TurnEndStatus::Interrupted, None)
        } else if let Some(error) = self.assistant_error.take() {
            TurnEnd::new(TurnEndStatus::Failed, Some(error))
        } else if result_failed(&result) {
            TurnEnd::new(TurnEndStatus::Failed, Some(result_error_text(&result)))
        } else {
            TurnEnd::new(TurnEndStatus::Completed, None)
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
