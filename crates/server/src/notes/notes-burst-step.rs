use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::ParkedStep;
use markhor_contract::tool_image::ToolImage;
use rusqlite::Connection;

use crate::attachment::files::AttachmentDir;
use crate::attachment::tool_image::{KeptImage, discard_files, keep_files};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::step_scope::StepScope;
use crate::run::tool_rows::{ToolResultRow, write_tool_call, write_tool_result};
use crate::store::handle::Store;

/* a burst's step: a tool block, no command */
pub fn record_burst_step(
    conn: &Connection,
    scope: &StepScope,
    step: ParkedStep,
    kept: &[KeptImage],
) -> Result<(), OpError> {
    let at = now(conn)?;
    let event = match step {
        ParkedStep::Call {
            tool_id,
            name,
            input,
        } => Event::RunToolCall(write_tool_call(conn, scope, tool_id, name, input)?),
        ParkedStep::Result {
            tool_id,
            is_error,
            output,
            ..
        } => {
            let row = ToolResultRow {
                tool_id,
                is_error,
                output,
                exit_code: None,
                kept,
            };

            Event::RunToolResult(write_tool_result(conn, scope, row)?)
        }
    };

    scope.journal(conn, &at, event)
}

/* images first, off the writer; then one write */
pub async fn apply_burst_step(
    store: &Store,
    dir: &AttachmentDir,
    conversation_id: ConversationId,
    burst_id: RunId,
    mut step: ParkedStep,
) -> Result<(), OpError> {
    let scope = StepScope {
        meta: store.meta(),
        conversation_id,
        command_id: None,
        run_id: burst_id,
    };
    let kept = keep(store, dir, conversation_id, images_of(&mut step)).await;
    let recorded = kept.clone();
    let written = store
        .write(move |tx| record_burst_step(tx, &scope, step, &kept))
        .await;

    if written.is_err()
        && !recorded.is_empty()
        && let Err(error) = discard_files(dir, recorded).await
    {
        tracing::warn!(%error, "orphaned burst images were not removed");
    }

    written
}

fn images_of(step: &mut ParkedStep) -> Vec<ToolImage> {
    match step {
        ParkedStep::Result { images, .. } => std::mem::take(images),
        ParkedStep::Call { .. } => Vec::new(),
    }
}

/* a lost image never fails the step */
async fn keep(
    store: &Store,
    dir: &AttachmentDir,
    conversation_id: ConversationId,
    images: Vec<ToolImage>,
) -> Vec<KeptImage> {
    keep_files(store, dir, conversation_id, images)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%error, %conversation_id, "burst images dropped");

            Vec::new()
        })
}

#[cfg(test)]
#[path = "notes-burst-step-tests.rs"]
mod tests;
