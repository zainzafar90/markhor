use rusqlite::Connection;
use zenro_contract::block::user_block_id;
use zenro_contract::command::{CommandKind, CommandStatus};
use zenro_contract::event::{Event, EventEnvelope, ResolveAction, RunEndStatus};
use zenro_contract::reconcile::RecoveryNote;

use crate::conversation::marks_row::save_marks;
use crate::history::block_write::{move_block_to_end, set_recovery};
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::queue::edit::apply_edit;
use crate::queue::reorder::apply_moves;
use crate::rebuild::blocks::{
    EventRow, approval_block, compaction_block, end_block, text_block, tool_call_block,
    tool_result_block, user_block,
};
use crate::rebuild::questions::{answer_question, question_block};
use crate::rebuild::state::{
    insert_command, resolve_approval, set_command, set_controls, set_conversation,
    set_native_controls, set_settings, set_title, touch_conversation,
};
use crate::rebuild::workspace::{join_project, replay_chat_workspace, replay_project};
use crate::run::steer::{mark_delivered, mark_requeued};
use crate::run::usage::save_checkpoint;

/* mirrors each write path, in journal order */
pub fn replay_event(conn: &Connection, envelope: EventEnvelope) -> Result<(), OpError> {
    let Some(conversation) = envelope.conversation_id else {
        return replay_project(conn, envelope);
    };

    let row = EventRow::from(&envelope, conversation);

    if !matches!(envelope.event, Event::ConversationMarked(_)) {
        touch_conversation(conn, conversation, &envelope.at)?;
    }

    match envelope.event {
        Event::ConversationMarked(marks) => save_marks(conn, conversation, &marks),
        Event::RunUsage(usage) => save_checkpoint(conn, conversation, &usage),
        Event::RunContext(_) => Ok(()),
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

            if accepted.receipt.kind == CommandKind::Interrupt {
                return insert_command(conn, &accepted.receipt, CommandStatus::Completed);
            }

            if accepted.receipt.kind == CommandKind::Steer {
                insert_command(conn, &accepted.receipt, CommandStatus::Steering)?;

                return user_block(conn, &row, accepted.receipt.command_id, accepted.text, &[]);
            }

            insert_command(conn, &accepted.receipt, CommandStatus::Queued)?;
            set_conversation(
                conn,
                conversation,
                "next_queue_position = next_queue_position + 1",
                None,
            )?;
            let command_id = accepted.receipt.command_id;

            user_block(conn, &row, command_id, accepted.text, &accepted.attachments)
        }
        Event::CommandRequeued { queue_position } => {
            mark_requeued(conn, row.command()?, queue_position)?;
            set_conversation(
                conn,
                conversation,
                "next_queue_position = next_queue_position + 1",
                None,
            )
        }
        Event::RunSteerDelivered {} => {
            mark_delivered(conn, row.command()?)?;
            move_block_to_end(conn, conversation, &user_block_id(row.command()?))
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
        Event::RunEnded { status, error } => {
            set_command(conn, &row, ended_status(status), None)?;
            end_block(conn, &row, status, error)
        }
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

fn ended_status(status: RunEndStatus) -> CommandStatus {
    match status {
        RunEndStatus::Completed => CommandStatus::Completed,
        RunEndStatus::Failed => CommandStatus::Failed,
        RunEndStatus::Interrupted => CommandStatus::Interrupted,
    }
}
