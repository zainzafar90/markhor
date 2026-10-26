use zenro_contract::block::{ConversationList, ConversationSummary};
use zenro_contract::ids::{ConversationId, ProjectId, WorktreeId};

use crate::account::store::stored_account;
use crate::command::receipt::{parse_harness, parse_uuid};
use crate::conversation::acp::stored_acp_agent;
use crate::conversation::controls::{parse_mode, parse_plan};
use crate::conversation::marks_row::{MARK_COLUMNS, marks_from_columns, read_mark_columns};
use crate::conversation::settings::SETTINGS_REVISION;
use crate::conversation::status::{
    STATUS_COLUMNS, StatusColumns, attention_kind, summarize_status,
};
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::schema_marks::OUTPUT_SEQ;

pub fn list_sql() -> String {
    format!(
        "SELECT c.conversation_id, c.title, c.last_activity_at, c.queue_paused_reason, c.harness,
        {STATUS_COLUMNS},
        c.project_id, c.worktree_id, c.default_model, {SETTINGS_REVISION},
        c.permission_mode, c.plan, c.effort, {OUTPUT_SEQ}, {MARK_COLUMNS},
        (SELECT a.parent_conversation_id FROM agent_creations a
         WHERE a.result_id = c.conversation_id AND a.kind = 'chat'),
        c.acp_agent, c.pending_switch, c.account_id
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
                    StatusColumns::read(row, 5)?,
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
                        row.get::<_, Option<String>>(23)?,
                        row.get::<_, Option<String>>(24)?,
                        row.get::<_, Option<String>>(25)?,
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
                    status_columns,
                    (project, worktree, default_model, settings_revision),
                    [mode, plan, effort],
                    (output_seq, marks, started_by, acp_agent, pending, account),
                ) = row?;
                let status = summarize_status(&status_columns.facts(paused_reason.is_some()));

                conversations.push(ConversationSummary {
                    conversation_id: ConversationId(parse_uuid(&id)?),
                    title,
                    status,
                    last_activity_at,
                    queue_paused_reason: paused_reason,
                    harness: parse_harness(&harness)?,
                    acp_agent: stored_acp_agent(acp_agent)?,
                    account_id: stored_account(account)?,
                    default_model,
                    settings_revision: to_u64(settings_revision)?,
                    permission_mode: parse_mode(&mode)?,
                    plan: parse_plan(&plan)?,
                    effort,
                    attention: attention_kind(
                        status,
                        status_columns.approval,
                        status_columns.question,
                    ),
                    project_id: project
                        .map(|id| parse_uuid(&id).map(ProjectId))
                        .transpose()?,
                    worktree_id: worktree
                        .map(|id| parse_uuid(&id).map(WorktreeId))
                        .transpose()?,
                    archived,
                    output_seq: to_u64(output_seq)?,
                    marks: marks_from_columns(marks)?,
                    pending_switch: pending.as_deref().map(serde_json::from_str).transpose()?,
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
