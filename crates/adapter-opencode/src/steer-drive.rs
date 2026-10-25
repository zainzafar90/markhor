use std::time::Duration;

use tokio::time::{Instant, timeout};
use zenro_contract::adapter::{AdapterEvent, SteerInput};
use zenro_contract::ids::CommandId;

use crate::bus::{Native, SteerNote};
use crate::drive::{Driver, Outcome};
use crate::http::HttpError;
use crate::steer_inbox::{Posted, Posting, SteerWake, inbox_id};

const CANCEL_SETTLE: Duration = Duration::from_secs(2);

impl Driver {
    pub(crate) async fn on_steer_wake(&mut self, wake: SteerWake) -> Option<Outcome> {
        match wake {
            SteerWake::Received(Some(steer)) => self.on_steer(steer),
            SteerWake::Received(None) => {}
            SteerWake::Posted(inbox, command_id, joined) => {
                self.on_posted(inbox, command_id, joined);

                if let Some(native) = self.steering.release() {
                    return Some(Outcome::Native(native));
                }
            }
            SteerWake::HoldExpired => {
                tracing::warn!(
                    session = %self.api.session,
                    "opencode steers never settled; ending the held turn"
                );

                return self
                    .steering
                    .held
                    .take()
                    .map(|(native, _)| Outcome::Native(native));
            }
        }

        self.post_next_steer();

        None
    }

    fn on_steer(&mut self, steer: SteerInput) {
        let inbox = inbox_id(&self.api.session, &steer.command_id);

        if self.steering.is_known(&inbox) {
            tracing::debug!(command_id = %steer.command_id, "repeated opencode steer ignored");

            return;
        }

        self.steering.waiting.push_back((inbox, steer));
    }

    /* one POST at a time keeps inbox order */
    pub(crate) fn post_next_steer(&mut self) {
        let can_post = self.prompt.is_none()
            && self.facts.prompt_accepted
            && !self.facts.interrupted
            && self.steering.held.is_none()
            && self.steering.posting.is_none();

        if !can_post {
            return;
        }

        let Some((inbox, steer)) = self.steering.waiting.pop_front() else {
            return;
        };

        let task = tokio::spawn(self.api.clone().steer(inbox.clone(), steer.text));

        self.steering.posting = Some(Posting {
            inbox,
            command_id: steer.command_id,
            task,
        });
    }

    fn on_posted(&mut self, inbox: String, command_id: CommandId, joined: Posted) {
        let maybe_taken = match joined {
            Ok(Ok(reply)) if reply.is_success() => true,
            Ok(Ok(reply)) => {
                tracing::warn!(%command_id, reply = %reply.excerpt(), "opencode refused a steer");

                false
            }
            Ok(Err(HttpError::Unreachable(reason))) => {
                tracing::warn!(%command_id, %reason, "opencode steer never left");

                false
            }
            /* unknown outcome: never resent */
            Ok(Err(HttpError::Unanswered(reason))) => {
                tracing::warn!(%command_id, %reason, "opencode steer outcome unknown");

                true
            }
            Err(error) => {
                tracing::warn!(%command_id, %error, "opencode steer task failed");

                true
            }
        };

        self.steering.posted(inbox, command_id, maybe_taken);
    }

    pub(crate) async fn settle_step(
        &mut self,
        note: Option<SteerNote>,
        end: Option<Native>,
    ) -> Option<Outcome> {
        match note {
            Some(SteerNote::Delivered(inbox)) => {
                if let Some(command_id) = self.steering.delivered(&inbox) {
                    let delivered = AdapterEvent::SteerDelivered { command_id };

                    if self.events.send(delivered).await.is_err() {
                        return Some(Outcome::ConsumerGone);
                    }
                }
            }
            Some(SteerNote::Cancelled(inbox)) => {
                if self.steering.cancelled(&inbox) {
                    tracing::info!(session = %self.api.session, "opencode cancelled a steer");
                }

                if let Some(native) = self.steering.release() {
                    return Some(Outcome::Native(native));
                }
            }
            Some(SteerNote::Resumed) => {
                self.steering.held = None;
                self.post_next_steer();
            }
            None => {}
        }

        self.end_or_hold(end?)
    }

    /* OpenCode runs undelivered steers in this turn */
    fn end_or_hold(&mut self, native: Native) -> Option<Outcome> {
        let holds =
            native == Native::Succeeded && !self.facts.interrupted && self.steering.in_opencode();

        if !holds {
            return Some(Outcome::Native(native));
        }

        tracing::debug!(session = %self.api.session, "opencode turn end held for steers");

        self.steering.held = Some((native, Instant::now() + self.timeouts.steer_hold));

        None
    }

    /* a later turn must not run them */
    pub(crate) async fn cancel_stranded_steers(&mut self) {
        let stranded = self.steering.stranded();

        if stranded.is_empty() {
            return;
        }

        let tasks: Vec<_> = stranded
            .into_iter()
            .map(|inbox| {
                let api = self.api.clone();

                tokio::spawn(async move { api.cancel_steer(&inbox).await })
            })
            .collect();

        let settle = async {
            for task in tasks {
                if let Ok(Err(error)) = task.await {
                    tracing::warn!(%error, "could not take back an opencode steer");
                }
            }
        };

        if timeout(CANCEL_SETTLE, settle).await.is_err() {
            tracing::warn!("opencode steer cancel still pending at turn end");
        }
    }
}
