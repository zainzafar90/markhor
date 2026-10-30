use std::path::Path;

use markhor_contract::harness::Harness;
use markhor_contract::run_end::EndReason;

use crate::dispatch::scheduler::Dispatcher;
use crate::run::record::RunOutcome;

/* a signed-out run stales the agent's status and its own account's */
pub async fn note_signed_out(
    ctx: &Dispatcher,
    harness: Harness,
    config_dir: Option<&Path>,
    outcome: &RunOutcome,
) {
    let signed_out = matches!(
        outcome,
        RunOutcome::Ended {
            reason: Some(EndReason::SignedOut),
            ..
        }
    );

    if !signed_out {
        return;
    }

    ctx.agent_cli.invalidate(harness);

    if let Some(folder) = config_dir {
        ctx.accounts.run_signed_out(folder).await;
    }
}
