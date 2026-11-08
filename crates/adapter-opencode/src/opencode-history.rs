use std::time::Duration;

use markhor_contract::adapter::AdapterError;
use markhor_contract::context_window::is_compact_command;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::Value;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::history_judge::{judge, judge_by_id};
use crate::history_read::Lookup;
use crate::launch::is_native_id;
use crate::prompt_id::prompt_message_id;
use crate::rfc3339::epoch_millis;
use crate::server::Starting;
use crate::session_api::SessionApi;

const CHECK_LIMIT: Duration = Duration::from_secs(30);
const CLOCK_SLACK_MS: i64 = 5_000;

pub struct HistoryCheck {
    pub session: String,
    pub cwd: String,
    pub prompt: String,
    /* match the id sent with the prompt */
    pub message_id: Option<String>,
    pub since: f64,
    pub resume: bool,
    pub shown_text: String,
}

pub enum Plan {
    Check(HistoryCheck),
    Answer(Reconciled),
}

pub fn plan(request: ReconcileRequest) -> Result<Plan, AdapterError> {
    let invalid = |reason: &str| AdapterError::InvalidRequest(reason.to_owned());

    if request.prompt.trim().is_empty() {
        return Err(invalid("reconcile prompt is empty"));
    }

    let dispatched = epoch_millis(&request.dispatched_at)
        .ok_or_else(|| invalid("dispatched_at is not RFC 3339"))?;

    if !is_native_id(&request.native_session_id.0, "ses") {
        return Ok(Plan::Answer(Reconciled::Unknown {
            reason: "no OpenCode session id was recorded".to_owned(),
        }));
    }

    let resume = request.history_expected();

    Ok(Plan::Check(HistoryCheck {
        session: request.native_session_id.0,
        cwd: request.cwd,
        message_id: (!is_compact_command(&request.prompt))
            .then(|| prompt_message_id(request.run_id)),
        prompt: request.prompt,
        since: (dispatched - CLOCK_SLACK_MS) as f64,
        resume,
        shown_text: request.shown_text,
    }))
}

pub fn answered(verdict: Reconciled) -> oneshot::Receiver<Reconciled> {
    let (sender, receiver) = oneshot::channel();

    let _ = sender.send(verdict);

    receiver
}

pub async fn reconcile(
    check: HistoryCheck,
    server: Starting,
    request_limit: Duration,
    reply: oneshot::Sender<Reconciled>,
) {
    let verdict = match timeout(CHECK_LIMIT, check.run(server, request_limit)).await {
        Ok(verdict) => verdict,
        Err(_) => Reconciled::Unknown {
            reason: format!("OpenCode history check took over {CHECK_LIMIT:?}"),
        },
    };

    tracing::info!(outcome = ?verdict.outcome(), "opencode reconcile finished");

    if reply.send(verdict).is_err() {
        tracing::debug!("opencode reconcile result had no receiver");
    }
}

impl HistoryCheck {
    fn judge(&self, messages: &[Value]) -> Reconciled {
        self.message_id
            .as_deref()
            .and_then(|id| judge_by_id(messages, id, &self.shown_text))
            .unwrap_or_else(|| judge(messages, &self.prompt, self.since, &self.shown_text))
    }

    async fn run(self, server: Starting, limit: Duration) -> Reconciled {
        let live = match server.live().await {
            Ok(live) => live,
            Err(reason) => {
                return Reconciled::Unknown {
                    reason: format!("OpenCode could not start: {reason}"),
                };
            }
        };

        let api = SessionApi {
            endpoint: live.endpoint,
            session: self.session.clone(),
            directory: self.cwd.clone(),
            limit,
        };

        match api.history_since(self.since).await {
            Ok(Lookup::Found(messages)) => self.judge(&messages),
            Ok(Lookup::SessionMissing) if !self.resume => Reconciled::NotStarted {
                evidence: "OpenCode has no such session".to_owned(),
            },
            Ok(Lookup::SessionMissing) => Reconciled::Unknown {
                reason: "OpenCode no longer has this session".to_owned(),
            },
            Err(reason) => Reconciled::Unknown { reason },
        }
    }
}

#[cfg(test)]
#[path = "history-shown-tests.rs"]
mod shown_tests;
