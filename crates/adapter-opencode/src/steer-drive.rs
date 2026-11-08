use markhor_contract::adapter::{AdapterEvent, SteerInput};
use tokio::time::Instant;

use crate::bus::{Native, SteerNote};
use crate::drive::{Driver, Outcome};
use crate::steer_inbox::{Posting, SteerWake, inbox_id};
use crate::steer_retract::post_outcome;

impl Driver {
    pub(crate) async fn on_steer_wake(&mut self, wake: SteerWake) -> Option<Outcome> {
        match wake {
            SteerWake::Received(Some(steer)) => {
                self.settle_queued_asks().await;
                self.on_steer(steer);
            }
            SteerWake::Received(None) => {}
            SteerWake::Posted(inbox, command_id, joined) => {
                let sent = post_outcome(command_id, joined).into_sent(command_id);

                self.steering.posted(inbox, sent);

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

        self.release_steers().await;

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
            && self.unsettled.is_empty()
            && (self.steering.held.is_none() || !self.steering.in_opencode())
            && self.steering.posting.is_none();

        if !can_post {
            if !self.unsettled.is_empty() && !self.steering.waiting.is_empty() {
                tracing::debug!(session = %self.api.session, "opencode steer held for unsettled asks");
            }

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

    pub(crate) async fn settle_step(
        &mut self,
        note: Option<SteerNote>,
        end: Option<Native>,
    ) -> Option<Outcome> {
        match note {
            Some(SteerNote::Delivered(inbox)) => {
                if self.command_ref_due && !self.steering.is_known(&inbox) {
                    self.command_ref_due = false;

                    let turn_ref = AdapterEvent::NativeTurn {
                        turn_ref: inbox.clone(),
                    };

                    if self.events.send(turn_ref).await.is_err() {
                        return Some(Outcome::ConsumerGone);
                    }
                }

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
                self.release_steers().await;
            }
            None => {}
        }

        self.end_or_hold(end?)
    }

    /* landing reply releases it this turn */
    fn steer_awaits_reply(&self) -> bool {
        !self.steering.waiting.is_empty() && !self.replies.inflight.is_empty()
    }

    /* OpenCode runs undelivered steers in this turn */
    fn end_or_hold(&mut self, native: Native) -> Option<Outcome> {
        let steer_pending = self.steering.in_opencode() || self.steer_awaits_reply();
        let holds = native == Native::Succeeded && !self.facts.interrupted && steer_pending;

        if !holds {
            return Some(Outcome::Native(native));
        }

        tracing::debug!(session = %self.api.session, "opencode turn end held for steers");

        self.steering.held = Some((native, Instant::now() + self.timeouts.steer_hold));

        None
    }
}
