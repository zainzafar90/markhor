use markhor_contract::adapter::SteerInput;
use markhor_contract::command::{CommandKind, CommandStatus, SubmitCommand};
use markhor_contract::ids::{ConversationId, RunId};
use rusqlite::Connection;
use tokio::sync::Notify;

use crate::command::decline::Declined;
use crate::command::steer::steerable_run;
use crate::command::target::active_run_matching;
use crate::dispatch::active_runs::ActiveRuns;
use crate::op_error::OpError;

/* what the command does once it is durable */
pub enum Wake {
    Nothing,
    Schedule,
    Interrupt(RunId),
    /* declines reach the agent first */
    Steer(RunId, Declined, SteerInput),
}

pub struct Placement {
    pub queue_position: u64,
    pub status: CommandStatus,
    pub wake: Wake,
}

/* three separate commands; none falls back to another */
pub fn place_command(
    tx: &Connection,
    conversation_id: ConversationId,
    body: &SubmitCommand,
    next_queue_position: u64,
) -> Result<Placement, OpError> {
    let placement = match body.kind {
        CommandKind::Interrupt => Placement {
            queue_position: 0,
            status: CommandStatus::Completed,
            wake: Wake::Interrupt(active_run_matching(tx, conversation_id, body)?),
        },
        CommandKind::Steer => {
            let run_id = steerable_run(tx, conversation_id, body.expected_run_id)?;
            let steer = SteerInput {
                command_id: body.command_id,
                text: body.text.clone(),
            };

            Placement {
                queue_position: 0,
                status: CommandStatus::Steering,
                wake: Wake::Steer(run_id, Declined::default(), steer),
            }
        }
        CommandKind::QueueNext => Placement {
            queue_position: next_queue_position,
            status: CommandStatus::Queued,
            wake: Wake::Schedule,
        },
    };

    Ok(placement)
}

/* runs after COMMIT, in commit order */
pub fn wake(wake: &Wake, scheduler: &Notify, active_runs: &ActiveRuns) {
    match wake {
        Wake::Nothing => {}
        Wake::Schedule => scheduler.notify_one(),
        Wake::Interrupt(run_id) => active_runs.interrupt(*run_id),
        Wake::Steer(run_id, declined, steer) => {
            active_runs.steer(*run_id, declined.clone(), steer.clone())
        }
    }
}
