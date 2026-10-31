use std::future::pending;

use markhor_contract::adapter::ApprovalDecision;
use tokio::sync::mpsc;
use tokio::task::JoinError;
use tokio::time::Instant;

use crate::approval::Ask;
use crate::approval_api::NO_QUESTIONS;
use crate::drive::Driver;
use crate::session_api::SessionApi;

/* session and kind, so a listing can tell it is gone */
pub(crate) type Unsettled = (String, &'static str);

/* only these kinds can be listed */
fn listed_kind(id: &str) -> &'static str {
    match id {
        id if id.starts_with("per_") => "permission",
        id if id.starts_with("frm_") => "form",
        _ => "",
    }
}

impl Driver {
    pub(crate) async fn on_ask(&mut self, ask: Ask) {
        match ask {
            Ask::Permission { session, id } => {
                self.pending.insert(id, session);
            }
            Ask::Settled { id } => {
                if self.pending.remove(&id).is_some() {
                    self.last_activity = Instant::now();
                }

                self.settled_ask(&id).await;
            }
            Ask::Form { id, form } => {
                self.forms.insert(id, form);
            }
            Ask::Question { session, id } => {
                let api = self.api.clone();

                /* a steer waits until the cancel is known to have landed */
                self.unsettled
                    .insert(id.clone(), (session.clone(), listed_kind(&id)));
                self.question_cancels.spawn(async move {
                    let landed = cancel(&api, &session, &id, NO_QUESTIONS).await;

                    (id, landed)
                });
            }
        }
    }

    pub(crate) async fn on_question_cancel(&mut self, done: Result<(String, bool), JoinError>) {
        match done {
            Ok((id, true)) => self.settled_ask(&id).await,
            Ok((id, false)) => tracing::warn!(%id, "an unsupported opencode question stays open"),
            Err(error) => tracing::warn!(%error, "opencode question cancel task failed"),
        }
    }

    /* answered inline: a later steer must follow */
    pub(crate) async fn on_decision(&mut self, decision: Option<ApprovalDecision>) {
        self.decide(decision).await;
        self.release_steers().await;
    }

    async fn decide(&mut self, decision: Option<ApprovalDecision>) {
        let Some(decision) = decision else {
            self.decisions = None;

            return;
        };

        let Some(session) = self.pending.get(&decision.native_id).cloned() else {
            tracing::warn!(
                native_id = %format!("{:.40}", decision.native_id),
                "decision for no pending opencode permission"
            );

            return;
        };

        /* the watchdog restarts after an answer */
        self.last_activity = Instant::now();

        if reply(&self.api, &session, &decision.native_id, decision.allow).await {
            self.pending.remove(&decision.native_id);
            self.unsettled.remove(&decision.native_id);
        } else {
            self.unsettled
                .insert(decision.native_id, (session, "permission"));
        }
    }

    /* the ask is gone, so a held steer may go */
    pub(crate) async fn settled_ask(&mut self, id: &str) {
        if self.unsettled.remove(id).is_some() {
            self.release_steers().await;
        }
    }

    /* every release first lets the queued denials and skips land */
    pub(crate) async fn release_steers(&mut self) {
        self.settle_queued_asks().await;
        self.post_next_steer();
    }

    /* a queued deny or skip precedes the steer; one that lands while another is delivered counts too */
    pub(crate) async fn settle_queued_asks(&mut self) {
        loop {
            if let Some(decision) = self
                .decisions
                .as_mut()
                .and_then(|queued| queued.try_recv().ok())
            {
                self.decide(Some(decision)).await;

                continue;
            }

            let Some(answer) = self
                .answers
                .as_mut()
                .and_then(|queued| queued.try_recv().ok())
            else {
                return;
            };

            self.answer(Some(answer)).await;
        }
    }
}

/* false: OpenCode may still be waiting on it */
pub async fn reply(api: &SessionApi, session: &str, permission: &str, allow: bool) -> bool {
    let Err(error) = api.reply_permission(session, permission, allow).await else {
        return true;
    };

    tracing::warn!(%error, allow, "could not answer an opencode permission");

    false
}

pub async fn cancel(api: &SessionApi, session: &str, form: &str, message: &str) -> bool {
    let Err(error) = api.cancel_form(session, form, message).await else {
        return true;
    };

    tracing::warn!(%error, message, "could not cancel an opencode form");

    false
}

pub async fn next_from<T>(receiver: &mut Option<mpsc::Receiver<T>>) -> Option<T> {
    match receiver {
        Some(receiver) => receiver.recv().await,
        None => pending().await,
    }
}
