use std::time::Duration;

use zenro_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use zenro_contract::event::Usage;

use crate::fake_barriers::Point;

pub const HANG_DIRECTIVE: &str = "[fake:hang]";

#[derive(Debug, Clone)]
pub enum Step {
    Delay(Duration),
    Emit(AdapterEvent),
    SessionStarted,
    Barrier(Point),
    Hang,
    CrashBeforeOutput,
    CrashMidOutput,
}

#[derive(Debug, Clone, Default)]
pub struct Script {
    pub steps: Vec<Step>,
}

impl Script {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn step(mut self, step: Step) -> Self {
        self.steps.push(step);

        self
    }

    pub fn session(self) -> Self {
        self.step(Step::SessionStarted)
    }

    pub fn delay_ms(self, millis: u64) -> Self {
        self.step(Step::Delay(Duration::from_millis(millis)))
    }

    pub fn text(self, text: &str) -> Self {
        self.step(Step::Emit(AdapterEvent::TextDelta(text.to_owned())))
    }

    pub fn reasoning(self, text: &str) -> Self {
        self.step(Step::Emit(AdapterEvent::ReasoningDelta(text.to_owned())))
    }

    pub fn tool_call(self, tool_id: &str, name: &str, input: &str) -> Self {
        self.step(Step::Emit(AdapterEvent::ToolCall {
            tool_id: tool_id.to_owned(),
            name: name.to_owned(),
            input: input.to_owned(),
        }))
    }

    pub fn tool_result(self, tool_id: &str, is_error: bool, output: &str) -> Self {
        self.step(Step::Emit(AdapterEvent::ToolResult {
            tool_id: tool_id.to_owned(),
            is_error,
            output: output.to_owned(),
        }))
    }

    pub fn usage(self, input_tokens: u64, output_tokens: u64) -> Self {
        self.step(Step::Emit(AdapterEvent::Usage(Usage {
            input_tokens,
            output_tokens,
            cache_read_tokens: None,
            cache_write_tokens: None,
        })))
    }

    pub fn barrier(self, point: Point) -> Self {
        self.step(Step::Barrier(point))
    }

    pub fn hang(self) -> Self {
        self.step(Step::Hang)
    }

    pub fn end(self, status: TurnEndStatus, error: Option<&str>) -> Self {
        self.step(Step::Emit(AdapterEvent::Ended {
            status,
            error: error.map(str::to_owned),
        }))
    }

    pub fn completed(self) -> Self {
        self.end(TurnEndStatus::Completed, None)
    }

    /* default when no script is queued */
    pub fn echo(request: &TurnRequest) -> Self {
        let started = Self::new().session().delay_ms(5);

        if request.text.contains(HANG_DIRECTIVE) {
            return started.text("working").hang();
        }

        started
            .text(&format!("Echo: {}", request.text))
            .usage(1, 1)
            .completed()
    }
}
