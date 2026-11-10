use markhor_contract::adapter::AdapterEvent;
use markhor_contract::question::AgentQuestion;

use crate::fake_script::{Script, Step};

impl Script {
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
            origin: None,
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
}
