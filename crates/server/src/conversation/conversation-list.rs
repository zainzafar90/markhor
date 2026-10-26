use zenro_contract::block::{
    AttentionKind, ConversationList, ConversationStatus, ConversationSummary,
};
use zenro_contract::ids::{ConversationId, ProjectId, WorktreeId};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::conversation::controls::{parse_mode, parse_plan};
use crate::conversation::marks_row::{MARK_COLUMNS, marks_from_columns, read_mark_columns};
use crate::conversation::settings::SETTINGS_REVISION;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::schema_marks::OUTPUT_SEQ;

pub struct StatusFacts {
    pub awaiting_answer: bool,
    pub running: bool,
    pub needs_attention: bool,
    pub paused: bool,
    pub queued: bool,
}

/* a pending ask outranks its own running run */
pub fn summarize_status(facts: &StatusFacts) -> ConversationStatus {
    if facts.awaiting_answer {
        return ConversationStatus::NeedsAttention;
    }

    if facts.running {
        return ConversationStatus::Running;
    }

    if facts.needs_attention {
        return ConversationStatus::NeedsAttention;
    }

    if facts.paused {
        return ConversationStatus::Paused;
    }

    if facts.queued {
        return ConversationStatus::Queued;
    }

    ConversationStatus::Idle
}

pub fn attention_kind(
    status: ConversationStatus,
    approval: bool,
    question: bool,
) -> Option<AttentionKind> {
    if status != ConversationStatus::NeedsAttention {
        return None;
    }

    if question {
        return Some(AttentionKind::Question);
    }

    if approval {
        return Some(AttentionKind::Approval);
    }

    Some(AttentionKind::Recovery)
}

pub fn list_sql() -> String {
    format!(
        "SELECT c.conversation_id, c.title, c.last_activity_at, c.queue_paused_reason, c.harness,
        EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                AND s.status IN ('dispatching', 'running')),
        EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                AND s.status = 'dispatch_unknown'),
        EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                AND s.status = 'queued'),
        EXISTS (SELECT 1 FROM approvals a WHERE a.conversation_id = c.conversation_id
                AND a.status = 'pending'),
        EXISTS (SELECT 1 FROM questions q WHERE q.conversation_id = c.conversation_id
                AND q.status = 'pending'),
        c.project_id, c.worktree_id, c.default_model, {SETTINGS_REVISION},
        c.permission_mode, c.plan, c.effort, {OUTPUT_SEQ}, {MARK_COLUMNS},
        (SELECT a.parent_conversation_id FROM agent_creations a
         WHERE a.result_id = c.conversation_id AND a.kind = 'chat')
     FROM conversations c WHERE (c.archived_at IS NOT NULL) = ?1
     ORDER BY c.last_activity_at DESC"
    )
}

/* archived: only archived chats; else only live ones */
pub async fn list_conversations(
    store: &Store,
    archived: bool,
) -> Result<ConversationList, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            let mut statement = conn.prepare_cached(&list_sql())?;
            let rows = statement.query_map([archived], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, bool>(5)?,
                    row.get::<_, bool>(6)?,
                    row.get::<_, bool>(7)?,
                    row.get::<_, bool>(8)?,
                    row.get::<_, bool>(9)?,
                    (
                        row.get::<_, Option<String>>(10)?,
                        row.get::<_, Option<String>>(11)?,
                        row.get::<_, String>(12)?,
                        row.get::<_, i64>(13)?,
                    ),
                    [row.get::<_, String>(14)?, row.get(15)?, row.get(16)?],
                    (
                        row.get::<_, i64>(17)?,
                        read_mark_columns(row, 18)?,
                        row.get::<_, Option<String>>(22)?,
                    ),
                ))
            })?;
            let mut conversations = Vec::new();

            for row in rows {
                let (
                    id,
                    title,
                    last_activity_at,
                    paused_reason,
                    harness,
                    running,
                    unknown,
                    queued,
                    approval,
                    question,
                    (project, worktree, default_model, settings_revision),
                    [mode, plan, effort],
                    (output_seq, marks, started_by),
                ) = row?;
                let facts = StatusFacts {
                    awaiting_answer: approval || question,
                    running,
                    needs_attention: unknown,
                    paused: paused_reason.is_some(),
                    queued,
                };
                let status = summarize_status(&facts);

                conversations.push(ConversationSummary {
                    conversation_id: ConversationId(parse_uuid(&id)?),
                    title,
                    status,
                    last_activity_at,
                    queue_paused_reason: paused_reason,
                    harness: parse_harness(&harness)?,
                    default_model,
                    settings_revision: to_u64(settings_revision)?,
                    permission_mode: parse_mode(&mode)?,
                    plan: parse_plan(&plan)?,
                    effort,
                    attention: attention_kind(status, approval, question),
                    project_id: project
                        .map(|id| parse_uuid(&id).map(ProjectId))
                        .transpose()?,
                    worktree_id: worktree
                        .map(|id| parse_uuid(&id).map(WorktreeId))
                        .transpose()?,
                    archived,
                    output_seq: to_u64(output_seq)?,
                    marks: marks_from_columns(marks)?,
                    started_by: started_by
                        .map(|id| parse_uuid(&id).map(ConversationId))
                        .transpose()?,
                });
            }

            Ok(ConversationList {
                environment_id: meta.environment_id,
                conversations,
            })
        })
        .await
}

#[cfg(test)]
#[path = "conversation-list-tests.rs"]
mod tests;
