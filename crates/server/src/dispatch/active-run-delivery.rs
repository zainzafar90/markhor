use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use markhor_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use markhor_contract::ids::RunId;
use tokio::sync::{Notify, mpsc, oneshot};

use crate::command::decline::Declined;

/* how long a committed decision waits for the agent to take it */
pub const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

const PENDING: u8 = 0;
const CLAIMED: u8 = 1;
const EXPIRED: u8 = 2;
const FAILED: u8 = 3;

/* who owns a decision: the worker that sends it, or the caller that expires it */
#[derive(Default)]
pub struct Settlement {
    state: AtomicU8,
    claimed: Notify,
}

impl Settlement {
    /* the worker, just before it sends; false: the caller already expired it */
    pub fn claim(&self) -> bool {
        let won = self
            .state
            .compare_exchange(PENDING, CLAIMED, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok();

        if won {
            self.claimed.notify_one();
        }

        won
    }

    fn fail(&self) {
        self.state.store(FAILED, Ordering::SeqCst);
    }

    /* true: the agent took it, or the worker holds it and will send it; false: expired here */
    pub async fn delivered_within(&self, acked: oneshot::Receiver<()>) -> bool {
        self.delivered_within_for(DELIVERY_TIMEOUT, acked).await
    }

    /* the clock starts when the worker claims it, not while it queues */
    async fn delivered_within_for(
        &self,
        limit: Duration,
        mut acked: oneshot::Receiver<()>,
    ) -> bool {
        let taken = tokio::select! {
            answered = &mut acked => matches!(answered, Ok(())),
            _ = self.claimed.notified() => matches!(
                tokio::time::timeout(limit, &mut acked).await,
                Ok(Ok(()))
            ),
        };

        taken || !self.expire()
    }

    /* the caller; false: the worker owns it and will send it */
    pub fn expire(&self) -> bool {
        [PENDING, FAILED].into_iter().any(|from| {
            self.state
                .compare_exchange(from, EXPIRED, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        })
    }
}

/* the caller waits on the ack, then expires the row unless the worker holds it */
pub struct Acked<T> {
    pub message: T,
    pub ack: oneshot::Sender<()>,
    pub settlement: Arc<Settlement>,
}

/* committed decisions and steers, in commit order */
pub enum Job {
    Steer {
        declined: Declined,
        steer: SteerInput,
    },
    Decision(Acked<ApprovalDecision>),
    Answer(Acked<QuestionAnswer>),
}

/* the adapter's channels, owned by the one delivery task */
pub struct ReplyChannels {
    pub decisions: mpsc::Sender<ApprovalDecision>,
    pub answers: mpsc::Sender<QuestionAnswer>,
    pub steers: mpsc::Sender<SteerInput>,
}

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error("the agent closed its {0} channel")]
    Closed(&'static str),
    #[error("the run ended first")]
    RunEnded,
}

/* ends with the run; a send waits for room, it is never dropped */
pub fn spawn_delivery(
    run_id: RunId,
    channels: ReplyChannels,
    mut ended: oneshot::Receiver<()>,
) -> mpsc::UnboundedSender<Job> {
    let (queue, mut jobs) = mpsc::unbounded_channel::<Job>();

    tokio::spawn(async move {
        while let Some(job) = jobs.recv().await {
            if let Err(failure) = deliver(&channels, job, &mut ended).await {
                tracing::warn!(
                    %run_id, %failure,
                    "decisions and steers not handed to the agent; steers wait for the run to end"
                );

                return;
            }
        }
    });

    queue
}

async fn deliver(
    channels: &ReplyChannels,
    job: Job,
    ended: &mut oneshot::Receiver<()>,
) -> Result<(), Failure> {
    match job {
        Job::Steer { declined, steer } => {
            for decision in declined.decisions {
                hand_over(&channels.decisions, decision, "decision", ended).await?;
            }

            for answer in declined.answers {
                hand_over(&channels.answers, answer, "answer", ended).await?;
            }

            hand_over(&channels.steers, steer, "steer", ended).await
        }
        Job::Decision(job) => acked(&channels.decisions, job, "decision", ended).await,
        Job::Answer(job) => acked(&channels.answers, job, "answer", ended).await,
    }
}

async fn hand_over<T>(
    channel: &mpsc::Sender<T>,
    message: T,
    what: &'static str,
    ended: &mut oneshot::Receiver<()>,
) -> Result<(), Failure> {
    tokio::select! {
        sent = channel.send(message) => sent.map_err(|_| Failure::Closed(what)),
        _ = ended => Err(Failure::RunEnded),
    }
}

/* once claimed it is sent even if the caller left: the decision is committed */
async fn acked<T>(
    channel: &mpsc::Sender<T>,
    Acked {
        message,
        ack,
        settlement,
    }: Acked<T>,
    what: &'static str,
    ended: &mut oneshot::Receiver<()>,
) -> Result<(), Failure> {
    if !settlement.claim() {
        return Ok(());
    }

    if let Err(failure) = hand_over(channel, message, what, ended).await {
        settlement.fail();

        return Err(failure);
    }

    let _ = ack.send(());

    Ok(())
}

#[cfg(test)]
#[path = "active-run-delivery-tests.rs"]
mod tests;
