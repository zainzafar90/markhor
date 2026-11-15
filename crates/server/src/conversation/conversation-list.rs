use std::collections::HashMap;

use markhor_contract::block::{AttentionKind, ConversationList, ConversationSummary};
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};

use crate::command::receipt::parse_uuid;
use crate::conversation::controls::{parse_mode, parse_plan};
use crate::conversation::marks_row::{MARK_COLUMNS, marks_from_columns, read_mark_columns};
use crate::conversation::settings::SETTINGS_REVISION;
use crate::conversation::settings_options::parse_options;
use crate::conversation::status::{
    STATUS_COLUMNS, StatusColumns, attention_kind, reads_awake, summarize_status,
};
use crate::conversation::summary_facts::{attention_for, last_outcomes, pending_asks};
use crate::handoff::key::AgentKey;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::schema_marks::OUTPUT_SEQ;
use crate::transfer::moves::{
    MOVE_COLUMNS, Raw as MoveRaw, parse_move, read_raw as read_move_raw, with_branch_note,
};

fn move_of(row: &rusqlite::Row<'_>, start: usize) -> rusqlite::Result<Option<MoveRaw>> {
    let transfer: Option<String> = row.get(start)?;

    match transfer {
        None => Ok(None),
        Some(_) => read_move_raw(row, start).map(Some),
    }
}

pub fn list_sql() -> String {
    format!(
        "SELECT c.conversation_id, c.title, c.last_activity_at, c.queue_paused_reason, c.harness,
        {STATUS_COLUMNS},
        c.project_id, c.worktree_id, c.default_model, {SETTINGS_REVISION},
        c.permission_mode, c.plan, c.effort, {OUTPUT_SEQ}, {MARK_COLUMNS},
        (SELECT a.parent_conversation_id FROM agent_creations a
         WHERE a.result_id = c.conversation_id AND a.kind = 'chat'),
        c.acp_agent, c.pending_switch, c.account_id, {MOVE_COLUMNS},
        (SELECT w.branch FROM worktrees w WHERE w.conversation_id = c.conversation_id
         AND w.state <> 'removed'), c.agent_options, c.last_model_at, c.context_tokens,
        EXISTS (SELECT 1 FROM worktrees w WHERE w.conversation_id = c.conversation_id
         AND w.state = 'active' AND w.pr_number IS NOT NULL)
     FROM conversations c LEFT JOIN chat_moves m ON m.conversation_id = c.conversation_id
        AND m.direction = COALESCE((SELECT 'to' FROM chat_moves x
            WHERE x.conversation_id = c.conversation_id AND x.direction = 'to'), 'from')
     WHERE (c.archived_at IS NOT NULL) = ?1
     ORDER BY c.last_activity_at DESC"
    )
}

/* archived: only archived chats; else only live ones */
pub async fn list_conversations(
    store: &Store,
    archived: bool,
    with_outcome: bool,
) -> Result<ConversationList, OpError> {
    let meta = store.meta();
    let background = store.background_tasks();

    store
        .read(move |conn| {
            let mut asks = pending_asks(conn)?;

            let mut outcomes = if with_outcome {
                last_outcomes(conn, archived)?
            } else {
                HashMap::new()
            };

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
                        row.get::<_, Option<String>>(24)?,
                        row.get::<_, Option<String>>(25)?,
                        row.get::<_, Option<String>>(26)?,
                        row.get::<_, Option<String>>(27)?,
                        move_of(row, 28)?,
                        row.get::<_, Option<String>>(33)?,
                        row.get::<_, Option<String>>(34)?,
                        (
                            row.get::<_, Option<String>>(35)?,
                            row.get::<_, Option<i64>>(36)?,
                            row.get::<_, bool>(37)?,
                        ),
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
                    (
                        output_seq,
                        marks,
                        started_by,
                        acp_agent,
                        pending,
                        account,
                        chat_move,
                        branch,
                        options,
                        (last_model_at, context_tokens, open_pr),
                    ),
                ) = row?;

                let chat_id = ConversationId(parse_uuid(&id)?);
                let (background_tasks, background_task_count, awake) = background.listed(chat_id);
                let wakeup_at = background.wakeup_shown(chat_id);
                let status = reads_awake(
                    summarize_status(&status_columns.facts(paused_reason.is_some())),
                    awake,
                );
                let ask = asks.remove(&id);

                let attention = attention_for(
                    attention_kind(status, status_columns.approval, status_columns.question),
                    ask.as_ref(),
                );

                let ask = ask.filter(|_| {
                    with_outcome
                        && matches!(
                            attention,
                            Some(AttentionKind::Approval | AttentionKind::Question)
                        )
                });

                let agent = AgentKey::from_columns(&harness, acp_agent, account)?;

                conversations.push(ConversationSummary {
                    conversation_id: chat_id,
                    title,
                    status,
                    last_activity_at,
                    queue_paused_reason: paused_reason,
                    harness: agent.harness,
                    acp_agent: agent.acp_agent,
                    account_id: agent.account,
                    default_model,
                    settings_revision: to_u64(settings_revision)?,
                    permission_mode: parse_mode(&mode)?,
                    plan: parse_plan(&plan)?,
                    effort,
                    agent_options: parse_options(options.as_deref())?,
                    attention,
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
                    chat_move: chat_move
                        .map(parse_move)
                        .transpose()?
                        .map(|link| with_branch_note(link, chat_id, branch.as_deref())),
                    last_run_outcome: outcomes.remove(&id),
                    pending_ask: ask,
                    background_tasks,
                    background_task_count,
                    wakeup_at,
                    last_model_at,
                    context_tokens: context_tokens.map(to_u64).transpose()?,
                    open_pr,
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
