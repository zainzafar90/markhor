use std::time::Duration;

use markhor_contract::adapter::ApprovalAnswer;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout};

use crate::approval_api::SKIPPED;
use crate::approval_drive::{cancel, reply};
use crate::drive::Driver;
use crate::session_api::SessionApi;

pub(crate) const CHILD_STOP: Duration = Duration::from_secs(10);

impl Driver {
    pub(crate) fn on_interrupt_signal(&mut self, sender_alive: bool) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;
        self.shells.stop_all();
        self.steering.expire_hold();
        self.interrupt_deadline = Some(Instant::now() + self.timeouts.interrupt_grace);

        if self.prompt.is_none() {
            self.send_interrupt();
        }
    }

    /* never before the prompt is resolved */
    pub fn send_interrupt(&mut self) {
        if self.interrupt_sent {
            return;
        }

        self.interrupt_sent = true;

        let api = self.api.clone();
        let inflight = &self.replies.inflight;
        let pending: Vec<(String, String)> = self
            .pending
            .drain()
            .filter(|(id, _)| !inflight.contains(id))
            .collect();
        let forms: Vec<(String, String)> = self
            .forms
            .drain()
            .map(|(id, form)| (id, form.session))
            .collect();
        let children: Vec<String> = self.normalizer.children.iter().cloned().collect();
        let known: Vec<String> = children
            .iter()
            .cloned()
            .chain([api.session.clone()])
            .collect();

        let limit = self.timeouts.interrupt_grace;

        /* pending asks settle first, never starving the interrupt */
        self.interrupt_task = Some(tokio::spawn(async move {
            let asks = async {
                for (form, session) in forms {
                    cancel(&api, &session, &form, SKIPPED).await;
                }

                for (permission, session) in pending {
                    reply(&api, &session, &permission, ApprovalAnswer::Deny).await;
                }
            };

            if timeout(limit, asks).await.is_err() {
                tracing::warn!("opencode asks were not settled before the interrupt");
            }

            let result = api.interrupt().await;

            match &result {
                Ok(interrupted) => tracing::debug!(interrupted, "opencode interrupt answered"),
                Err(error) => tracing::warn!(%error, "opencode interrupt failed"),
            }

            let children = stop_children(&api, children).await && no_stray(&api, &known).await;

            result.map(|parent| Stopped { parent, children })
        }));
    }

    pub fn interrupt_native(&mut self) {
        if self.facts.prompt_accepted && !self.live.is_gone() {
            self.send_interrupt();
        }
    }
}

/* an ended parent has nothing to stop */
#[derive(Debug)]
pub(crate) struct Stopped {
    pub parent: bool,
    pub children: bool,
}

/* refusals count only when the child is idle */
async fn child_stopped(api: &SessionApi, child: &str, interrupted: bool) -> bool {
    if interrupted {
        return true;
    }

    api.session_running(child)
        .await
        .is_ok_and(|running| !running)
}

/* no child listing; unseen busy may be strays */
async fn no_stray(api: &SessionApi, known: &[String]) -> bool {
    match api.busy_beyond(known).await {
        Ok(strays) if strays.is_empty() => true,
        Ok(strays) => {
            tracing::warn!(?strays, "opencode has busy sessions the stop did not cover");

            false
        }
        Err(error) => {
            tracing::warn!(%error, "could not check for sub-agents created around the stop");

            false
        }
    }
}

/* background sub-agents outlive their parent's stop */
async fn stop_children(api: &SessionApi, children: Vec<String>) -> bool {
    let mut stops = JoinSet::new();
    let mut stopped = true;

    for child in children {
        let api = api.clone();

        stops.spawn(async move {
            let result = match api.interrupt_session(&child).await {
                Ok(interrupted) => Ok(child_stopped(&api, &child, interrupted).await),
                Err(error) => Err(error),
            };

            (result, child)
        });
    }

    let all = async {
        while let Some(joined) = stops.join_next().await {
            match joined {
                Ok((Ok(true), _)) => {}
                Ok((Ok(false), child)) => {
                    tracing::warn!(%child, "opencode sub-agent stop is unconfirmed");
                    stopped = false;
                }
                Ok((Err(error), child)) => {
                    tracing::debug!(%error, %child, "opencode sub-agent interrupt failed");
                    stopped = false;
                }
                Err(_) => stopped = false,
            }
        }
    };

    if timeout(CHILD_STOP, all).await.is_err() {
        tracing::warn!("stopping opencode sub-agents timed out");

        return false;
    }

    stopped
}

/* false when the sender is gone */
pub async fn became_true(flag: &mut watch::Receiver<bool>) -> bool {
    flag.wait_for(|value| *value).await.is_ok()
}
