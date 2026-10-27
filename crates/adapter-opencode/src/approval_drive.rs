use std::future::pending;

use tokio::sync::mpsc;
use tokio::time::Instant;
use zenro_contract::adapter::ApprovalDecision;

use crate::api::SessionApi;
use crate::approval::Ask;
use crate::approval_api::NO_QUESTIONS;
use crate::drive::{Driver, Outcome};

impl Driver {
    pub(crate) fn on_ask(&mut self, ask: Ask) {
        match ask {
            Ask::Permission { session, id } => {
                self.pending.insert(id, session);
            }
            Ask::Settled { id } => {
                if self.pending.remove(&id).is_some() {
                    self.last_activity = Instant::now();
                }
            }
            Ask::Form { id, form } => {
                self.forms.insert(id, form);
            }
            Ask::Question { session, id } => {
                let api = self.api.clone();

                tokio::spawn(async move {
                    cancel(&api, &session, &id, NO_QUESTIONS).await;
                });
            }
        }
    }

    /* answered inline: a later steer must follow; a refused reply ends the turn unknown */
    pub(crate) async fn on_decision(
        &mut self,
        decision: Option<ApprovalDecision>,
    ) -> Option<Outcome> {
        let Some(decision) = decision else {
            self.decisions = None;

            return None;
        };

        let Some(session) = self.pending.remove(&decision.native_id) else {
            tracing::warn!(
                native_id = %format!("{:.40}", decision.native_id),
                "decision for no pending opencode permission"
            );

            return None;
        };

        /* the watchdog restarts after an answer */
        self.last_activity = Instant::now();

        match reply(&self.api, &session, &decision.native_id, decision.allow).await {
            Ok(()) => None,
            Err(error) => Some(Outcome::Unsettled(format!(
                "opencode did not take a permission reply: {error}"
            ))),
        }
    }

    /* a queued deny or skip precedes the steer; a failed one holds it */
    pub(crate) async fn settle_queued_asks(&mut self) -> Option<Outcome> {
        while let Some(decision) = self
            .decisions
            .as_mut()
            .and_then(|queued| queued.try_recv().ok())
        {
            if let Some(unsettled) = self.on_decision(Some(decision)).await {
                return Some(unsettled);
            }
        }

        while let Some(answer) = self
            .answers
            .as_mut()
            .and_then(|queued| queued.try_recv().ok())
        {
            self.on_answer(Some(answer)).await;
        }

        None
    }
}

pub async fn reply(
    api: &SessionApi,
    session: &str,
    permission: &str,
    allow: bool,
) -> Result<(), String> {
    api.reply_permission(session, permission, allow)
        .await
        .inspect_err(
            |error| tracing::warn!(%error, allow, "could not answer an opencode permission"),
        )
}

pub async fn cancel(api: &SessionApi, session: &str, form: &str, message: &str) {
    if let Err(error) = api.cancel_form(session, form, message).await {
        tracing::warn!(%error, message, "could not cancel an opencode form");
    }
}

pub async fn next_from<T>(receiver: &mut Option<mpsc::Receiver<T>>) -> Option<T> {
    match receiver {
        Some(receiver) => receiver.recv().await,
        None => pending().await,
    }
}
