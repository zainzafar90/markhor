use std::future::pending;

use tokio::sync::mpsc;
use tokio::time::Instant;
use zenro_contract::adapter::ApprovalDecision;

use crate::api::SessionApi;
use crate::approval::Ask;
use crate::drive::Driver;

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
            Ask::Question { session, id } => {
                let api = self.api.clone();

                tokio::spawn(async move {
                    if let Err(error) = api.cancel_question(&session, &id).await {
                        tracing::warn!(%error, "could not reject an opencode question");
                    }
                });
            }
        }
    }

    pub(crate) fn on_decision(&mut self, decision: Option<ApprovalDecision>) {
        let Some(decision) = decision else {
            self.decisions = None;

            return;
        };

        let Some(session) = self.pending.remove(&decision.native_id) else {
            tracing::warn!(
                native_id = %format!("{:.40}", decision.native_id),
                "decision for no pending opencode permission"
            );

            return;
        };

        /* the watchdog restarts after an answer */
        self.last_activity = Instant::now();

        let api = self.api.clone();

        tokio::spawn(async move {
            reply(&api, &session, &decision.native_id, decision.allow).await;
        });
    }
}

pub async fn reply(api: &SessionApi, session: &str, permission: &str, allow: bool) {
    if let Err(error) = api.reply_permission(session, permission, allow).await {
        tracing::warn!(%error, allow, "could not answer an opencode permission");
    }
}

pub async fn next_decision(
    decisions: &mut Option<mpsc::Receiver<ApprovalDecision>>,
) -> Option<ApprovalDecision> {
    match decisions {
        Some(decisions) => decisions.recv().await,
        None => pending().await,
    }
}
