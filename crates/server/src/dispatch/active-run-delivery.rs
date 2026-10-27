use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use tokio::sync::{mpsc, oneshot};
use zenro_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use zenro_contract::ids::RunId;

use crate::command::decline::Declined;

const PENDING: u8 = 0;
const CLAIMED: u8 = 1;
const EXPIRED: u8 = 2;
const FAILED: u8 = 3;

/* who owns a decision: the worker that sends it, or the caller that expires it */
#[derive(Default)]
pub struct Settlement(AtomicU8);

impl Settlement {
    /* the worker, just before it sends; false: the caller already expired it */
    pub fn claim(&self) -> bool {
        self.0
            .compare_exchange(PENDING, CLAIMED, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    fn fail(&self) {
        self.0.store(FAILED, Ordering::SeqCst);
    }

    /* the caller; false: the worker owns it and will send it */
    pub fn expire(&self) -> bool {
        [PENDING, FAILED].into_iter().any(|from| {
            self.0
                .compare_exchange(from, EXPIRED, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        })
    }
}

/* committed decisions and steers, in commit order */
pub enum Job {
    Steer {
        declined: Declined,
        steer: SteerInput,
    },
    /* the caller waits on the ack, then expires the row unless the worker holds it */
    Decision {
        decision: ApprovalDecision,
        ack: oneshot::Sender<()>,
        settlement: Arc<Settlement>,
    },
    Answer {
        answer: QuestionAnswer,
        ack: oneshot::Sender<()>,
        settlement: Arc<Settlement>,
    },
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
        Job::Decision {
            decision,
            ack,
            settlement,
        } => {
            acked(
                &channels.decisions,
                decision,
                "decision",
                (ack, settlement),
                ended,
            )
            .await
        }
        Job::Answer {
            answer,
            ack,
            settlement,
        } => {
            acked(
                &channels.answers,
                answer,
                "answer",
                (ack, settlement),
                ended,
            )
            .await
        }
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
    message: T,
    what: &'static str,
    (ack, settlement): (oneshot::Sender<()>, Arc<Settlement>),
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
