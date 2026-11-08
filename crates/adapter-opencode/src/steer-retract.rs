use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::CommandId;
use tokio::time::{Instant, timeout_at};

use crate::drive::Driver;
use crate::http::HttpError;
use crate::steer_inbox::{Posted, Posting, Sent};

pub enum PostOutcome {
    /* refused or never sent: requeue is safe */
    NotTaken,
    Taken,
    Unknown(String),
}

impl PostOutcome {
    /* None: OpenCode never took it */
    pub fn into_sent(self, command_id: CommandId) -> Option<Sent> {
        let unknown = match self {
            Self::NotTaken => return None,
            Self::Taken => None,
            Self::Unknown(reason) => Some(reason),
        };

        Some(Sent {
            command_id,
            unknown,
        })
    }
}

pub fn post_outcome(command_id: CommandId, joined: Posted) -> PostOutcome {
    match joined {
        Ok(Ok(reply)) if reply.is_success() => PostOutcome::Taken,
        /* a 5xx can follow a stored steer */
        Ok(Ok(reply)) if !(400..500).contains(&reply.status) => {
            tracing::warn!(%command_id, reply = %reply.excerpt(), "opencode steer may be stored");

            PostOutcome::Taken
        }
        Ok(Ok(reply)) => {
            tracing::warn!(%command_id, reply = %reply.excerpt(), "opencode refused a steer");

            PostOutcome::NotTaken
        }
        Ok(Err(HttpError::Unreachable(reason))) => {
            tracing::warn!(%command_id, %reason, "opencode steer never left");

            PostOutcome::NotTaken
        }
        /* unknown outcome: never resent */
        Ok(Err(HttpError::Unanswered(reason))) => {
            tracing::warn!(%command_id, %reason, "opencode steer outcome unknown");

            PostOutcome::Unknown(format!("steer POST unanswered: {reason}"))
        }
        Err(error) => {
            tracing::warn!(%command_id, %error, "opencode steer task failed");

            PostOutcome::Unknown(format!("steer POST task failed: {error}"))
        }
    }
}

impl Driver {
    /* a later turn must not run them */
    pub(crate) async fn cancel_stranded_steers(&mut self) {
        let (posting, mut stranded) = self.steering.stranded();

        /* the POST wait and every DELETE share one deadline */
        let deadline = Instant::now() + self.timeouts.request;

        if let Some(post) = posting {
            stranded.extend(self.settle_posting(post, deadline).await);
        }

        for (inbox, sent) in stranded {
            let Some(reason) = self.retract(&inbox, sent.unknown, deadline).await else {
                continue;
            };

            tracing::warn!(command_id = %sent.command_id, %reason, "opencode may still hold a steer");

            let unknown = AdapterEvent::SteerUnknown {
                command_id: sent.command_id,
                reason,
            };

            if self.events.send(unknown).await.is_err() {
                tracing::debug!("opencode steer unknown after its receiver closed");
            }
        }
    }

    async fn settle_posting(&self, post: Posting, deadline: Instant) -> Option<(String, Sent)> {
        let Posting {
            inbox,
            command_id,
            mut task,
        } = post;

        let outcome = match timeout_at(deadline, &mut task).await {
            Ok(joined) => post_outcome(command_id, joined),
            Err(_) => {
                task.abort();

                PostOutcome::Unknown("steer POST still running at turn end".to_owned())
            }
        };

        outcome.into_sent(command_id).map(|sent| (inbox, sent))
    }

    /* None: provably gone, so requeue is safe */
    async fn retract(
        &self,
        inbox: &str,
        unknown: Option<String>,
        deadline: Instant,
    ) -> Option<String> {
        let cancelled = match timeout_at(deadline, self.api.cancel_steer(inbox)).await {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(format!("could not take the steer back: {error}")),
            Err(_) => Some("taking the steer back timed out".to_owned()),
        };

        unknown.or(cancelled)
    }
}
