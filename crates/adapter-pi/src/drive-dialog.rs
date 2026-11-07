use markhor_contract::adapter::{ApprovalDecision, QuestionAnswer};
use serde_json::Value;
use tokio::time::Instant;

use crate::dialog::{Asked, Dialog, classify};
use crate::drive_state::{Driver, Phase};
use crate::reference_path::{ALLOW, verdict};
use crate::wire::{dialog_value_line, text_at};

impl Driver {
    pub fn on_dialog(&mut self, body: &Value) {
        match classify(body) {
            Dialog::Guard { id, path } => {
                let answer = verdict(&self.guard, &path, self.home.as_deref());

                if answer != ALLOW {
                    tracing::debug!("denied a pi write into a reference folder");
                }

                self.stdin.send(dialog_value_line(&id, &answer));
            }
            Dialog::Ask { pending, event } => {
                if self.facts.interrupted || self.wake_open || self.phase == Phase::Booting {
                    self.stdin.send(pending.refusal_line());

                    return;
                }

                self.pending
                    .insert(text_at(body, "/id").to_owned(), pending);
                self.emit(vec![*event]);
            }
            Dialog::Ignore => {}
        }
    }

    pub fn on_decision(&mut self, decision: ApprovalDecision) {
        let confirm = self
            .pending
            .get(&decision.native_id)
            .is_some_and(|pending| matches!(pending.asked, Asked::Confirm));

        let Some(pending) = confirm
            .then(|| self.pending.remove(&decision.native_id))
            .flatten()
        else {
            tracing::debug!(native_id = %decision.native_id, "ignored decision for an unknown pi dialog");

            return;
        };

        self.last_output = Instant::now();
        self.stdin
            .send(pending.decision_line(decision.answer.allows()));
    }

    pub fn on_answer(&mut self, answer: QuestionAnswer) {
        let question = self
            .pending
            .get(&answer.native_id)
            .is_some_and(|pending| !matches!(pending.asked, Asked::Confirm));

        let Some(pending) = question
            .then(|| self.pending.remove(&answer.native_id))
            .flatten()
        else {
            tracing::debug!(native_id = %answer.native_id, "ignored answer for an unknown pi dialog");

            return;
        };

        self.last_output = Instant::now();
        self.stdin.send(pending.answer_line(&answer));
    }

    pub fn next_dialog_expiry(&self) -> Option<Instant> {
        self.pending
            .values()
            .filter_map(|pending| pending.expires)
            .min()
    }

    /* pi answered these itself and moved on */
    pub fn expire_dialogs(&mut self) {
        let now = Instant::now();
        let before = self.pending.len();

        self.pending
            .retain(|_, pending| pending.expires.is_none_or(|at| at > now));

        if self.pending.len() < before {
            tracing::debug!("pi timed out an extension dialog");
            self.last_output = now;
        }
    }

    /* pi waits on each open dialog */
    pub fn cancel_pending(&mut self) {
        for pending in std::mem::take(&mut self.pending).into_values() {
            self.stdin.send(pending.refusal_line());
        }
    }
}
