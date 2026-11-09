use std::sync::Arc;

use markhor_contract::context_window::is_compact_command;
use markhor_contract::event::RunEndStatus;
use markhor_contract::reply::ErrorCode;
use tokio::sync::watch;

use super::finish;
use super::launch::{Launch, launch};
use crate::dispatch::input::{Input, prepare_input};
use crate::dispatch::outcome::ended;
use crate::dispatch::scheduler::Dispatcher;
use crate::handoff::lost_resume::restart_after_lost_resume;
use crate::op_error::OpError;
use crate::queue::claim::Claim;
use crate::run::record::RunScope;

/* a cut or a compaction has nothing to rebuild from a brief */
fn refuse_fresh_start(claim: &Claim) -> Result<(), OpError> {
    let why = match (&claim.cut, is_compact_command(&claim.text)) {
        (Some(_), _) => "The agent's session is gone, so this fork or rewind cannot continue.",
        (None, true) => "The agent's session is gone, so there is nothing to compact.",
        (None, false) => return Ok(()),
    };

    Err(OpError::rejected(ErrorCode::Unsupported, why))
}

/* the original claim again, on a fresh session with the history brief */
pub(super) async fn retry_fresh(
    ctx: &Arc<Dispatcher>,
    mut claim: Claim,
    scope: &RunScope,
    interrupt: &watch::Receiver<bool>,
) -> Result<(), OpError> {
    let restarted = match refuse_fresh_start(&claim) {
        Ok(()) => {
            let (meta, chat, run) = (scope.meta, claim.conversation_id, claim.run_id);
            let lost = claim.native_session_id.clone();

            ctx.store
                .write(move |tx| restart_after_lost_resume(tx, meta, chat, run, &lost))
                .await
        }
        Err(error) => Err(error),
    };

    match restarted {
        Ok(session) => {
            claim.native_session_id = session;
            claim.resume = false;
            claim.switching = true;
        }
        Err(OpError::Rejected { message, .. }) => {
            return finish(ctx, scope, ended(RunEndStatus::Failed, message)).await;
        }
        Err(error) => return Err(error),
    }

    let input = match prepare_input(ctx, scope, &mut claim).await? {
        Input::Ready(input) => input,
        Input::Stop(outcome) => return finish(ctx, scope, outcome).await,
    };

    match launch(ctx, claim, input, scope, interrupt).await? {
        Launch::Done => Ok(()),
        Launch::ResumeLost => {
            let again = "The agent lost its new session too; nothing was sent.";

            finish(ctx, scope, ended(RunEndStatus::Failed, again)).await
        }
    }
}
