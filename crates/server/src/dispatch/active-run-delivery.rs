use tokio::sync::{mpsc, oneshot};
use zenro_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use zenro_contract::ids::RunId;

use crate::command::decline::Declined;

/* committed decisions and steers, in commit order */
pub enum Job {
    Steer {
        declined: Declined,
        steer: SteerInput,
    },
    /* the caller waits on the ack; dropping it cancels the job */
    Decision {
        decision: ApprovalDecision,
        ack: oneshot::Sender<()>,
    },
    Answer {
        answer: QuestionAnswer,
        ack: oneshot::Sender<()>,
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
        Job::Decision { decision, ack } => {
            acked(&channels.decisions, decision, "decision", ack, ended).await
        }
        Job::Answer { answer, ack } => acked(&channels.answers, answer, "answer", ack, ended).await,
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

/* a caller that gave up skips the job; the send is cancelled whole */
async fn acked<T>(
    channel: &mpsc::Sender<T>,
    message: T,
    what: &'static str,
    mut ack: oneshot::Sender<()>,
    ended: &mut oneshot::Receiver<()>,
) -> Result<(), Failure> {
    tokio::select! {
        sent = hand_over(channel, message, what, ended) => {
            sent?;

            let _ = ack.send(());

            Ok(())
        }
        _ = ack.closed() => Ok(()),
    }
}
