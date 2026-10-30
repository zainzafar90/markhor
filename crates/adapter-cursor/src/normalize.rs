use std::collections::HashSet;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::usage::TokenCounts;

use crate::cursor_usage::usage_of;
use crate::tool_call::{plan_text, tool_input, tool_name, tool_outcome};
use crate::wire::{Frame, Kind};

/* the final frame as the CLI sent it */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunResult {
    pub is_error: bool,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Normalizer {
    announced: bool,
    streamed_text: bool,
    called: HashSet<String>,
    /* started tools still without a result */
    pub open_tools: HashSet<String>,
    pub saw_output: bool,
    pub result: Option<RunResult>,
    model: String,
}

impl Normalizer {
    pub fn frame(&mut self, frame: Frame) -> Vec<AdapterEvent> {
        let mut events = self.announce(&frame);

        match frame.kind {
            Kind::Init { model } => self.model = model,
            Kind::Assistant { text } => events.extend(self.text(text)),
            Kind::ToolStarted { id, tool } => events.extend(self.tool_started(id, &tool)),
            Kind::ToolDone { id, tool } => events.extend(self.tool_done(id, &tool)),
            Kind::Thinking { text } => events.extend(Self::reasoning(text)),
            Kind::Result {
                is_error,
                text,
                usage,
            } => events.extend(self.finish(is_error, text, usage)),
            Kind::Ignored => {}
        }

        events
    }

    /* the first frame that names a session starts it */
    fn announce(&mut self, frame: &Frame) -> Vec<AdapterEvent> {
        if self.announced || frame.session.is_empty() {
            return Vec::new();
        }

        self.announced = true;

        if let Kind::Init { model } = &frame.kind {
            self.model.clone_from(model);
        }

        vec![AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(frame.session.clone()),
            model: self.model.clone(),
        }]
    }

    fn text(&mut self, text: String) -> Option<AdapterEvent> {
        if text.is_empty() {
            return None;
        }

        self.saw_output = true;
        self.streamed_text = true;

        Some(AdapterEvent::TextDelta(text))
    }

    /* thinking is not an action: it never counts as output */
    fn reasoning(text: String) -> Option<AdapterEvent> {
        (!text.is_empty()).then_some(AdapterEvent::ReasoningDelta(text))
    }

    fn tool_started(&mut self, id: String, tool: &serde_json::Value) -> Vec<AdapterEvent> {
        if id.is_empty() || !self.called.insert(id.clone()) {
            return Vec::new();
        }

        self.saw_output = true;
        self.open_tools.insert(id.clone());

        let mut events = vec![AdapterEvent::ToolCall {
            tool_id: id,
            name: tool_name(tool),
            input: tool_input(tool),
        }];

        /* plan mode puts the plan only inside this tool call */
        if let Some(plan) = plan_text(tool) {
            self.streamed_text = true;
            events.push(AdapterEvent::TextDelta(plan));
        }

        events
    }

    fn tool_done(&mut self, id: String, tool: &serde_json::Value) -> Vec<AdapterEvent> {
        if id.is_empty() {
            return Vec::new();
        }

        let mut events = self.tool_started(id.clone(), tool);
        let (is_error, output) = tool_outcome(tool);

        self.open_tools.remove(&id);
        events.push(AdapterEvent::ToolResult {
            tool_id: id,
            is_error,
            output,
        });

        events
    }

    /* the final text wins; send what streaming missed */
    fn finish(
        &mut self,
        is_error: bool,
        text: String,
        usage: Option<TokenCounts>,
    ) -> Vec<AdapterEvent> {
        let missed = !is_error && !self.streamed_text && !text.is_empty();
        let shown = missed.then(|| AdapterEvent::TextDelta(text.clone()));

        self.saw_output |= missed;
        self.result = Some(RunResult { is_error, text });

        let usage = usage.map(|run| AdapterEvent::Usage(usage_of(run, &self.model)));

        shown.into_iter().chain(usage).collect()
    }
}

#[cfg(test)]
#[path = "normalize-tests.rs"]
mod tests;
