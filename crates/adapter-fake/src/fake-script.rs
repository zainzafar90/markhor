use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::question::AgentQuestion;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};

use crate::fake_barriers::Point;

pub const HANG_DIRECTIVE: &str = "[fake:hang]";
pub const APPROVAL_DIRECTIVE: &str = "[fake:approval]";

#[derive(Debug, Clone)]
pub enum Step {
    Delay(Duration),
    Emit(AdapterEvent),
    SessionStarted,
    Barrier(Point),
    Hang,
    Stream {
        deltas: Vec<String>,
        every: Duration,
    },
    Think {
        deltas: Vec<String>,
        every: Duration,
    },
    AwaitDecision {
        native_id: String,
        allow: Vec<Step>,
        deny: Vec<Step>,
        /* false: the native reply fails, nothing is remembered */
        confirms_session: bool,
    },
    AwaitAnswer {
        native_id: String,
    },
    DropDecisions,
    DropAnswers,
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

    pub fn stream(self, deltas: Vec<String>, every: Duration) -> Self {
        self.step(Step::Stream { deltas, every })
    }

    pub fn think(self, deltas: Vec<String>, every: Duration) -> Self {
        self.step(Step::Think { deltas, every })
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

    pub fn usage(self, uncached_input_tokens: u64, output_tokens: u64) -> Self {
        let run = TokenCounts {
            uncached_input_tokens,
            output_tokens,
            ..TokenCounts::default()
        };

        self.step(Step::Emit(AdapterEvent::Usage(Usage {
            scope: UsageScope::SelfOnly,
            completeness: UsageCompleteness::Complete,
            run: Some(run),
            session: None,
            models: Vec::new(),
        })))
    }

    /* asks, then waits; the answer picks the branch */
    pub fn approval(self, ask: [&str; 3], allow: Script, deny: Script) -> Self {
        self.approval_unanswered(ask).step(Step::AwaitDecision {
            native_id: ask[0].to_owned(),
            allow: allow.steps,
            deny: deny.steps,
            confirms_session: true,
        })
    }

    /* like approval, but offers allow-for-session */
    pub fn approval_rememberable(self, ask: [&str; 3], allow: Script, deny: Script) -> Self {
        self.rememberable(ask, allow, deny, true)
    }

    /* the native reply fails; no grant */
    pub fn approval_rememberable_unconfirmed(
        self,
        ask: [&str; 3],
        allow: Script,
        deny: Script,
    ) -> Self {
        self.rememberable(ask, allow, deny, false)
    }

    fn rememberable(
        self,
        ask: [&str; 3],
        allow: Script,
        deny: Script,
        confirms_session: bool,
    ) -> Self {
        self.approval_asked(ask, true).step(Step::AwaitDecision {
            native_id: ask[0].to_owned(),
            allow: allow.steps,
            deny: deny.steps,
            confirms_session,
        })
    }

    /* [native_id, tool_name, summary]; later steps still run */
    pub fn approval_unanswered(self, ask: [&str; 3]) -> Self {
        self.approval_asked(ask, false)
    }

    fn approval_asked(self, [native_id, tool_name, summary]: [&str; 3], remember: bool) -> Self {
        self.step(Step::Emit(AdapterEvent::ApprovalRequested {
            native_id: native_id.to_owned(),
            tool_name: tool_name.to_owned(),
            summary: summary.to_owned(),
            can_allow_session: remember,
        }))
    }

    /* asks, waits, then echoes the answer */
    pub fn question(self, native_id: &str, questions: Vec<AgentQuestion>) -> Self {
        self.question_unanswered(native_id, questions)
            .step(Step::AwaitAnswer {
                native_id: native_id.to_owned(),
            })
    }

    pub fn question_unanswered(self, native_id: &str, questions: Vec<AgentQuestion>) -> Self {
        self.step(Step::Emit(AdapterEvent::QuestionAsked {
            native_id: native_id.to_owned(),
            questions,
        }))
    }

    pub fn drop_answers(self) -> Self {
        self.step(Step::DropAnswers)
    }

    pub fn drop_decisions(self) -> Self {
        self.step(Step::DropDecisions)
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
}
