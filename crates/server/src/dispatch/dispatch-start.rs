use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{AdapterError, TurnHandle, TurnRequest};
use markhor_contract::event::RunEndStatus;
use markhor_contract::harness::Harness;
use markhor_contract::reconcile::BoundaryAsk;

use crate::dispatch::outcome::ended;
use crate::dispatch::scheduler::Dispatcher;
use crate::process::own::{ProcessIdentity, owned_process};
use crate::process::spawn_attempt::record_spawn_attempt;
use crate::run::record::RunOutcome;
use crate::secrets::mask_fields::agent_secrets;

const START_TIMEOUT: Duration = Duration::from_secs(30);

/* refusal here leaves the parked agent untouched */
pub(super) fn check_turn(
    ctx: &Arc<Dispatcher>,
    harness: Harness,
    request: &TurnRequest,
) -> Result<(), RunOutcome> {
    let Some(adapter) = ctx.adapters.get(harness) else {
        return Ok(());
    };

    adapter
        .validate_turn(request)
        .map_err(|error| ended(RunEndStatus::Failed, start_error_text(&error)))
}

/* nothing is spawned unless this commits */
pub(super) async fn note_spawn_attempt(
    ctx: &Arc<Dispatcher>,
    harness: Harness,
    request: &TurnRequest,
) -> Result<(), RunOutcome> {
    let run_id = request.run_id;
    let boundary = transcript_boundary(ctx, harness, request).await;

    ctx.store
        .write(move |tx| record_spawn_attempt(tx, run_id, boundary))
        .await
        .map_err(|error| {
            tracing::error!(%run_id, %error, "spawn attempt not recorded; agent not started");

            ended(
                RunEndStatus::Failed,
                "The server could not record the start, so the agent was not started.".to_owned(),
            )
        })
}

/* none: no adapter boundary, or reading failed */
async fn transcript_boundary(
    ctx: &Arc<Dispatcher>,
    harness: Harness,
    request: &TurnRequest,
) -> Option<u64> {
    let adapter = ctx.adapters.get(harness).cloned()?;
    let ask = BoundaryAsk {
        native_session_id: request.native_session_id.clone(),
        cwd: request.cwd.clone(),
        config_dir: request.spawn.config_dir.clone(),
    };

    match tokio::task::spawn_blocking(move || adapter.transcript_boundary(&ask)).await {
        Ok(boundary) => boundary,
        Err(join) => {
            tracing::warn!(run_id = %request.run_id, %join, "transcript boundary not read");

            None
        }
    }
}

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

    /* parked notes may come before the pump */
    ctx.store.parked_masks().set(
        request.conversation_id,
        &agent_secrets(request.spawn.env.hidden()),
    );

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
        Ok(Ok(Err(error))) => Err(ended(RunEndStatus::Failed, start_error_text(&error))),
        Ok(Err(join)) => Err(RunOutcome::Unknown {
            reason: format!("start_turn panicked: {join}"),
        }),
        Err(_) => Err(RunOutcome::Unknown {
            reason: "start_turn timed out".to_owned(),
        }),
    }
}

/* a refusal is the adapter's own plain sentence */
fn start_error_text(error: &AdapterError) -> String {
    match error {
        AdapterError::InvalidRequest(reason) | AdapterError::Unsupported(reason) => reason.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::agent_input_limits::InputOverload;

    use super::*;

    #[test]
    fn a_refused_request_shows_its_reason_without_a_prefix() {
        let refused = AdapterError::InvalidRequest("Cursor cannot keep it read-only".into());
        let missing = AdapterError::BinaryNotFound("cursor-agent".into());
        let too_old = AdapterError::Unsupported("Cursor 1 is too old for Markhor.".into());

        assert_eq!(
            start_error_text(&refused),
            "Cursor cannot keep it read-only"
        );
        assert_eq!(
            start_error_text(&missing),
            "agent binary not found: cursor-agent"
        );
        assert_eq!(
            start_error_text(&too_old),
            "Cursor 1 is too old for Markhor."
        );
    }

    #[test]
    fn an_overload_shows_its_plain_sentence() {
        let full = AdapterError::from(InputOverload::Lines { limit: 256 });

        assert_eq!(
            start_error_text(&full),
            "The agent has too many messages waiting (256)."
        );
    }
}

#[cfg(test)]
#[path = "dispatch-start-mask-tests.rs"]
mod mask_tests;
