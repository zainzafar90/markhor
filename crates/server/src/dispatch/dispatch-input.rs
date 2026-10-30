use markhor_contract::context_window::is_compact_command;
use markhor_contract::event::RunEndStatus;

use crate::dispatch::outcome::ended;
use crate::dispatch::references::{TurnInput, turn_input};
use crate::dispatch::scheduler::Dispatcher;
use crate::handoff::dispatch::prepare_text;
use crate::op_error::OpError;
use crate::queue::claim::Claim;
use crate::run::input::record_sent_text;
use crate::run::record::{RunOutcome, RunScope};

pub enum Input {
    Ready(TurnInput),
    /* the turn ends here, before the agent starts */
    Stop(RunOutcome),
}

fn failed(reason: String) -> Input {
    Input::Stop(ended(RunEndStatus::Failed, reason))
}

/* the text the agent sees: brief on a switch's first turn, files, references */
pub async fn prepare_input(
    ctx: &Dispatcher,
    scope: &RunScope,
    claim: &mut Claim,
) -> Result<Input, OpError> {
    if is_compact_command(&claim.text) && !claim.resume {
        return Ok(failed(
            "Nothing to compact: the agent has no session yet.".to_owned(),
        ));
    }

    if claim.switching {
        match prepare_text(&ctx.store, *scope, claim.text.clone()).await {
            Ok(text) => claim.text = text,
            Err(OpError::Rejected { message, .. }) => return Ok(failed(message)),
            Err(error) => return Err(error),
        }
    }

    let input = match turn_input(&ctx.store, &ctx.attachments, claim).await {
        Ok(input) => input,
        Err(error) => {
            return Ok(failed(format!("could not prepare the turn input: {error}")));
        }
    };
    let (run_id, sent) = (claim.run_id, input.0.clone());

    ctx.store
        .write(move |tx| record_sent_text(tx, run_id, &sent))
        .await?;

    Ok(Input::Ready(input))
}
