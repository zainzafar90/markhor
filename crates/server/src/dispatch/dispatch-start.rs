use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{TurnHandle, TurnRequest};
use markhor_contract::event::RunEndStatus;
use markhor_contract::harness::Harness;

use crate::dispatch::outcome::ended;
use crate::dispatch::scheduler::Dispatcher;
use crate::process::own::{ProcessIdentity, owned_process};
use crate::run::record::RunOutcome;

const START_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) async fn start_turn(
    ctx: &Arc<Dispatcher>,
    harness: Harness,
    request: TurnRequest,
) -> Result<(TurnHandle, ProcessIdentity), RunOutcome> {
    let Some(adapter) = ctx.adapters.get(harness).cloned() else {
        return Err(ended(
            RunEndStatus::Failed,
            format!("harness {} is not enabled on this server", harness.as_str()),
        ));
    };
    let run_id = request.run_id;
    let started = tokio::time::timeout(
        START_TIMEOUT,
        tokio::task::spawn_blocking(move || {
            adapter.start_turn(request).map(|handle| {
                let owned = owned_process(run_id, handle.process_group);

                (handle, owned)
            })
        }),
    )
    .await;

    match started {
        Ok(Ok(Ok(started))) => Ok(started),
        Ok(Ok(Err(error))) => Err(ended(RunEndStatus::Failed, error.to_string())),
        Ok(Err(join)) => Err(RunOutcome::Unknown {
            reason: format!("start_turn panicked: {join}"),
        }),
        Err(_) => Err(RunOutcome::Unknown {
            reason: "start_turn timed out".to_owned(),
        }),
    }
}
