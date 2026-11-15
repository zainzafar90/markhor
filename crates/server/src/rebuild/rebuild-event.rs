use markhor_contract::block::user_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{CreatedFacts, Event, EventEnvelope, ResolveAction};
use markhor_contract::reconcile::RecoveryNote;
use rusqlite::Connection;

use crate::conversation::marks_row::save_marks;
use crate::conversation::model_activity::note_model_activity;
use crate::conversation::settings_options::save_options;
use crate::handoff::chosen::note_chosen;
use crate::handoff::replay::{replay_handoff_event, reset_agent};
use crate::handoff::start::{project_run_settled, project_run_started};
use crate::history::block_cancel_note::note_cancelled_unknown;
use crate::history::block_write::{move_block_to_end, set_recovery};
use crate::import::owner::claim_session;
use crate::import::write::{adopt_native_id, insert_imported_block, record_import};
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::queue::edit::apply_edit;
use crate::queue::reorder::apply_moves;
use crate::queue::retire::retire_for_unknown_steer;
use crate::rebuild::blocks::{EventRow, compaction_block, text_block};
use crate::rebuild::commands::{
    replay_accepted, replay_delivered, replay_promoted, replay_requeued,
};
use crate::rebuild::conversation_column::ConversationColumn;
use crate::rebuild::event_run::replay_run_event;
use crate::rebuild::quiet::is_quiet;
use crate::rebuild::state::{
    set_command, set_controls, set_conversation, set_native_controls, set_settings, set_title,
    touch_conversation,
};
use crate::rebuild::workspace::{join_project, replay_chat_workspace, replay_project};
use crate::rewind::replay::replay_rewind_event;
use crate::run::usage::save_checkpoint;
use crate::timeline::bookmark::store_bookmark;
use crate::todo::record::store_items;
use crate::transfer::replay::replay_transfer_event;

/* mirrors each write path, in journal order */
pub fn replay_event(conn: &Connection, envelope: EventEnvelope) -> Result<(), OpError> {
    let Some(conversation) = envelope.conversation_id else {
        return replay_project(conn, envelope);
    };

    let row = EventRow::from(&envelope, conversation);

    if !is_quiet(&envelope.event) {
        touch_conversation(conn, conversation, &envelope.at)?;
    }

    match envelope.event {
        Event::MessageBookmarked {
            block_id,
            bookmarked,
        } => store_bookmark(conn, conversation, &block_id.0, bookmarked, &envelope.at),
        Event::ConversationMarked(marks) => save_marks(conn, conversation, &marks),
        event @ (Event::ConversationRewound(_)
        | Event::ConversationRewindUndone { .. }
        | Event::ConversationRewindInterrupted { .. }
        | Event::ConversationForked(_)
        | Event::RunNativeTurn { .. }) => replay_rewind_event(conn, &row, event),
        Event::ConversationImported(imported) => {
            adopt_native_id(conn, conversation, &imported.native_session_id)?;
            claim_session(
                conn,
                conversation,
                imported.harness.as_str(),
                &imported.native_session_id.0,
            )?;
            record_import(conn, conversation, &imported, &envelope.at)
        }
        Event::ConversationMessageImported(block) => {
            insert_imported_block(conn, conversation, &block)
        }
        Event::RunTodos(todos) => store_items(conn, conversation, &todos.items, envelope.seq),
        Event::RunUsage(usage) => save_checkpoint(conn, conversation, &usage),
        Event::RunContext(fill) => {
            note_model_activity(conn, conversation, &envelope.at, Some(fill.used_tokens))
        }
        Event::RunMcpServer(_)
        | Event::RunCompacting { .. }
        | Event::CheckpointCaptured(_)
        | Event::GitProgress(_)
        | Event::PrUpdated(_)
        | Event::FileSaved(_)
        | Event::ScheduleChanged {}
        | Event::RunCommandsChanged {}
        | Event::AccountsChanged {}
        | Event::McpToolCalled(_)
        | Event::ProjectAgentToolsChanged(_) => Ok(()),
        Event::RunCompacted(compacted) => {
            note_model_activity(
                conn,
                conversation,
                &envelope.at,
                compacted.compaction.after_tokens,
            )?;

            compaction_block(conn, &row, compacted.block_id, compacted.trigger)
        }
        event @ (Event::ConversationArchived {}
        | Event::ConversationUnarchived {}
        | Event::ProjectCreated(_)
        | Event::ProjectUpdated(_)
        | Event::ProjectRemoved { .. }
        | Event::WorktreeCreated(_)
        | Event::WorktreeStateChanged(_)
        | Event::WorktreePublished(_)
        | Event::ConversationFolderChanged(_)
        | Event::UsageLimitsObserved(_)) => {
            replay_chat_workspace(conn, conversation, &envelope.at, envelope.seq, event)
        }
        event @ (Event::ConversationAgentSwitched(_) | Event::RunHandoff(_)) => {
            replay_handoff_event(conn, &row, event)
        }
        event @ (Event::ConversationMovedIn(_)
        | Event::ConversationBlocksMoved(_)
        | Event::ConversationMovedOut(_)) => replay_transfer_event(conn, conversation, event),
        Event::ConversationCreated(CreatedFacts {
            title,
            project_id,
            subagents,
            default_model,
            harness,
            acp_agent,
            account_id,
            ..
        }) => {
            reset_agent(conn, conversation, harness, acp_agent.as_ref(), account_id)?;
            set_title(conn, conversation, &title, None)?;
            set_settings(conn, conversation, subagents, &default_model)?;
            set_native_controls(conn, conversation)?;
            join_project(conn, conversation, project_id, &envelope.at)
        }
        Event::ConversationSettingsChanged {
            subagents,
            default_model,
            permission_mode,
            plan,
            effort,
            agent_options,
        } => {
            note_chosen(conn, conversation, permission_mode, plan)?;
            set_settings(conn, conversation, subagents, &default_model)?;
            save_options(conn, conversation, agent_options)?;
            set_controls(conn, conversation, permission_mode, plan, &effort)
        }
        Event::CommandEdited { text } => apply_edit(conn, row.command()?, &text),
        Event::QueueReordered { moves } => apply_moves(conn, &moves),
        Event::ConversationTitled { title, source } => {
            set_title(conn, conversation, &title, Some(source))
        }
        Event::RunReconciled { outcome, evidence } => {
            set_recovery(conn, row.command()?, &RecoveryNote { outcome, evidence })
        }
        Event::CommandAccepted(accepted) => {
            touch_project(conn, conversation, &envelope.at)?;
            replay_accepted(conn, &row, accepted)
        }
        Event::CommandRequeued { queue_position, .. } => {
            replay_requeued(conn, &row, queue_position)
        }
        Event::RunSteerDelivered {} => replay_delivered(conn, &row),
        Event::CommandPromoted {} => replay_promoted(conn, &row),
        Event::ConversationParkedReply { block_id, text } => {
            text_block(conn, &row, block_id, "assistant_text", &text)
        }
        Event::ConversationParkedTool { block_id, text } => {
            text_block(conn, &row, block_id, "notice", &text)
        }
        Event::CommandResolved { action } => {
            let (status, resolution) = match action {
                ResolveAction::Cancel => (CommandStatus::Cancelled, "cancel"),
                ResolveAction::MarkDone => (CommandStatus::Completed, "mark_done"),
            };

            retire_for_unknown_steer(conn, conversation, row.command()?)?;

            if action == ResolveAction::Cancel {
                note_cancelled_unknown(conn, row.command()?)?;
            }

            set_command(conn, &row, status, Some(resolution))
        }
        Event::QueuePaused { reason } => set_conversation(
            conn,
            conversation,
            ConversationColumn::QueuePausedReason,
            Some(&reason),
        ),
        Event::QueueResumed { .. } => set_conversation(
            conn,
            conversation,
            ConversationColumn::QueuePausedCleared,
            None,
        ),
        Event::RunStarted {
            native_session_id, ..
        } => {
            set_command(conn, &row, CommandStatus::Running, None)?;
            move_block_to_end(conn, conversation, &user_block_id(row.command()?))?;

            project_run_started(conn, conversation, &native_session_id)
        }
        Event::RunDispatchUnknown { .. } => {
            set_command(conn, &row, CommandStatus::DispatchUnknown, None)?;

            /* unknown-delivery steer has no run of its own */
            let Some(run) = row.run_id else {
                return Ok(());
            };

            project_run_settled(conn, conversation, run, row.command()?)
        }
        event @ (Event::RunText { .. }
        | Event::RunReasoning { .. }
        | Event::RunToolCall(_)
        | Event::RunToolResult(_)
        | Event::RunEnded { .. }
        | Event::RunNotice { .. }
        | Event::RunApprovalRequested { .. }
        | Event::RunApprovalResolved { .. }
        | Event::RunQuestionAsked { .. }
        | Event::RunQuestionAnswered { .. }) => replay_run_event(conn, &row, event),
    }
}
