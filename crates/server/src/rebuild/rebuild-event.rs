use rusqlite::Connection;
use zenro_contract::block::user_block_id;
use zenro_contract::command::CommandStatus;
use zenro_contract::event::{Event, EventEnvelope, ResolveAction};
use zenro_contract::reconcile::RecoveryNote;

use crate::conversation::marks_row::save_marks;
use crate::history::block_write::{move_block_to_end, set_recovery};
use crate::import::write::{adopt_native_id, insert_imported_block, record_import};
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::queue::edit::apply_edit;
use crate::queue::reorder::apply_moves;
use crate::rebuild::blocks::{
    EventRow, approval_block, compaction_block, end_block, notice_block, text_block,
    tool_call_block, tool_result_block,
};
use crate::rebuild::commands::{
    ended_status, replay_accepted, replay_delivered, replay_promoted, replay_requeued,
};
use crate::rebuild::questions::{answer_question, question_block};
use crate::rebuild::state::{
    resolve_approval, set_command, set_controls, set_conversation, set_native_controls,
    set_settings, set_title, touch_conversation,
};
use crate::rebuild::workspace::{join_project, replay_chat_workspace, replay_project};
use crate::rewind::cut::settle_on_start;
use crate::rewind::native::store_native_turn;
use crate::rewind::replay::{replay_forked, replay_rewound, replay_undone};
use crate::run::usage::save_checkpoint;
use crate::timeline::bookmark::store_bookmark;
use crate::todo::record::store_items;

/* mirrors each write path, in journal order */
pub fn replay_event(conn: &Connection, envelope: EventEnvelope) -> Result<(), OpError> {
    let Some(conversation) = envelope.conversation_id else {
        return replay_project(conn, envelope);
    };

    let row = EventRow::from(&envelope, conversation);

    if !matches!(
        envelope.event,
        Event::ConversationMarked(_) | Event::MessageBookmarked { .. } | Event::GitProgress(_)
    ) {
        touch_conversation(conn, conversation, &envelope.at)?;
    }

    match envelope.event {
        Event::MessageBookmarked {
            block_id,
            bookmarked,
        } => store_bookmark(conn, conversation, &block_id.0, bookmarked, &envelope.at),
        Event::ConversationMarked(marks) => save_marks(conn, conversation, &marks),
        Event::ConversationRewound(rewound) => {
            replay_rewound(conn, conversation, &rewound, &envelope.at)
        }
        Event::ConversationRewindUndone { rewind_id } => replay_undone(conn, rewind_id),
        Event::ConversationForked(forked) => {
            replay_forked(conn, conversation, &forked, &envelope.at)
        }
        Event::RunNativeTurn { turn_ref } => {
            store_native_turn(conn, conversation, row.run()?, &turn_ref)
        }
        Event::GitProgress(_) => Ok(()),
        Event::ConversationImported(imported) => {
            adopt_native_id(conn, conversation, &imported.native_session_id)?;
            record_import(conn, conversation, &imported, &envelope.at)
        }
        Event::ConversationMessageImported(block) => {
            insert_imported_block(conn, conversation, &block)
        }
        Event::RunTodos(todos) => store_items(conn, conversation, &todos.items, envelope.seq),
        Event::RunUsage(usage) => save_checkpoint(conn, conversation, &usage),
        Event::RunContext(_) | Event::CheckpointCaptured(_) => Ok(()),
        Event::RunCompacted(compacted) => compaction_block(conn, &row, compacted.block_id),
        event @ (Event::ConversationArchived {}
        | Event::ConversationUnarchived {}
        | Event::ProjectCreated(_)
        | Event::ProjectUpdated(_)
        | Event::ProjectRemoved { .. }
        | Event::WorktreeCreated(_)
        | Event::WorktreeStateChanged { .. }
        | Event::WorktreePublished { .. }
        | Event::UsageLimitsObserved(_)) => {
            replay_chat_workspace(conn, conversation, &envelope.at, event)
        }
        Event::ConversationCreated {
            title,
            project_id,
            subagents,
            default_model,
            ..
        } => {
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
        } => {
            set_settings(conn, conversation, subagents, &default_model)?;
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
        Event::CommandRequeued { queue_position } => replay_requeued(conn, &row, queue_position),
        Event::RunSteerDelivered {} => replay_delivered(conn, &row),
        Event::CommandPromoted {} => replay_promoted(conn, &row),
        Event::ConversationParkedReply { block_id, text } => {
            text_block(conn, &row, block_id, "assistant_text", &text)
        }
        Event::CommandResolved { action } => {
            let (status, resolution) = match action {
                ResolveAction::Cancel => (CommandStatus::Cancelled, "cancel"),
                ResolveAction::MarkDone => (CommandStatus::Completed, "mark_done"),
            };

            set_command(conn, &row, status, Some(resolution))
        }
        Event::QueuePaused { reason } => set_conversation(
            conn,
            conversation,
            "queue_paused_reason = ?2",
            Some(&reason),
        ),
        Event::QueueResumed { .. } => {
            set_conversation(conn, conversation, "queue_paused_reason = NULL", None)
        }
        Event::RunStarted {
            native_session_id, ..
        } => {
            set_command(conn, &row, CommandStatus::Running, None)?;
            move_block_to_end(conn, conversation, &user_block_id(row.command()?))?;
            settle_on_start(conn, conversation)?;
            set_conversation(
                conn,
                conversation,
                "resume_session_id = ?2",
                Some(&native_session_id.0),
            )
        }
        Event::RunText { block_id, text } => {
            text_block(conn, &row, block_id, "assistant_text", &text)
        }
        Event::RunReasoning { block_id, text } => {
            text_block(conn, &row, block_id, "reasoning", &text)
        }
        Event::RunToolCall {
            tool_id,
            name,
            input_preview,
            input_blob_id,
        } => tool_call_block(conn, &row, tool_id, name, input_preview, input_blob_id),
        Event::RunToolResult {
            tool_id,
            is_error,
            output_preview,
            blob_id,
        } => tool_result_block(conn, &row, tool_id, is_error, output_preview, blob_id),
        Event::RunEnded {
            status,
            error,
            reason,
        } => {
            set_command(conn, &row, ended_status(status), None)?;
            end_block(conn, &row, status, error, reason)
        }
        Event::RunNotice {
            block_id,
            kind,
            text,
        } => notice_block(conn, &row, block_id, kind, text),
        Event::RunDispatchUnknown { .. } => {
            set_command(conn, &row, CommandStatus::DispatchUnknown, None)
        }
        Event::RunApprovalRequested {
            approval_id,
            tool_name,
            summary,
        } => approval_block(conn, &row, approval_id, tool_name, summary),
        Event::RunApprovalResolved {
            approval_id,
            status,
        } => resolve_approval(conn, &row, approval_id, status),
        Event::RunQuestionAsked {
            question_id,
            questions,
        } => question_block(conn, &row, question_id, questions),
        Event::RunQuestionAnswered {
            question_id,
            status,
            answers,
        } => answer_question(conn, &row, question_id, status, answers),
    }
}
