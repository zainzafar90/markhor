use markhor_contract::adapter::{AdapterEvent, QuestionAnswer};
use markhor_contract::question::AgentQuestion;
use serde_json::Value;
use tokio::time::Instant;

use crate::approval_pending::{Pending, Waiting};
use crate::drive::Driver;
use crate::question::{answer_line, skip_line};
use crate::wire::native_id;

impl Driver {
    pub fn ask_questions(
        &mut self,
        id: &Value,
        questions: Vec<AgentQuestion>,
    ) -> Vec<AdapterEvent> {
        if self.facts.interrupted {
            self.stdin.send(skip_line(id));

            return Vec::new();
        }

        let native_id = native_id(id);
        let pending = Pending {
            rpc_id: id.clone(),
            waiting: Waiting::Question,
        };

        self.pending.insert(native_id.clone(), pending);

        vec![AdapterEvent::QuestionAsked {
            native_id,
            questions,
        }]
    }

    pub fn on_answer(&mut self, answer: QuestionAnswer) {
        let Some(rpc_id) = self.take_question(&answer.native_id) else {
            tracing::debug!(
                native_id = %answer.native_id,
                "ignored answer for an unknown codex question"
            );

            return;
        };

        self.last_output = Instant::now();

        let line = match answer.skipped {
            true => skip_line(&rpc_id),
            false => answer_line(&rpc_id, &answer.answers),
        };

        self.stdin.send(line);
    }

    fn take_question(&mut self, native_id: &str) -> Option<Value> {
        match self.pending.remove(native_id)? {
            Pending {
                rpc_id,
                waiting: Waiting::Question,
            } => Some(rpc_id),
            approval => {
                self.pending.insert(native_id.to_owned(), approval);

                None
            }
        }
    }
}
