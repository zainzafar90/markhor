use std::time::Duration;

use tokio::sync::mpsc;
use zenro_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use zenro_contract::ids::RunId;

use crate::command::decline::Declined;

const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Delivery {
    pub declined: Declined,
    pub steer: SteerInput,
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
    #[error("the agent did not take the {0} in time")]
    TimedOut(&'static str),
}

/* commit order in, agent order out; a failure stops every later steer */
pub fn spawn_delivery(run_id: RunId, channels: ReplyChannels) -> mpsc::UnboundedSender<Delivery> {
    let (queue, mut jobs) = mpsc::unbounded_channel::<Delivery>();

    tokio::spawn(async move {
        while let Some(job) = jobs.recv().await {
            let command_id = job.steer.command_id;

            if let Err(failure) = deliver(&channels, job).await {
                tracing::warn!(
                    %run_id, %command_id, %failure,
                    "steer and later steers not handed to the agent; they wait for the run to end"
                );

                return;
            }
        }
    });

    queue
}

async fn deliver(channels: &ReplyChannels, job: Delivery) -> Result<(), Failure> {
    for decision in job.declined.decisions {
        hand_over(&channels.decisions, decision, "decision").await?;
    }

    for answer in job.declined.answers {
        hand_over(&channels.answers, answer, "answer").await?;
    }

    hand_over(&channels.steers, job.steer, "steer").await
}

/* a timed-out send is cancelled whole: nothing was queued */
async fn hand_over<T>(
    channel: &mpsc::Sender<T>,
    message: T,
    what: &'static str,
) -> Result<(), Failure> {
    match tokio::time::timeout(DELIVERY_TIMEOUT, channel.send(message)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) => Err(Failure::Closed(what)),
        Err(_) => Err(Failure::TimedOut(what)),
    }
}
