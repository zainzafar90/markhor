use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::chat_group::{
    ChatGroupView, GroupMemberState, GroupMemberView, GroupPlacement,
};
use zenro_contract::ids::{ConversationId, GroupId, ProjectId, WorktreeId};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::op_error::OpError;

type MemberRow = (
    u32,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

/* live_only hides started members whose chat is archived */
pub fn group_view(
    conn: &Connection,
    id: GroupId,
    live_only: bool,
) -> Result<Option<ChatGroupView>, OpError> {
    let head: Option<(String, String, Option<String>, String)> = conn
        .query_row(
            "SELECT title, placement, project_id, created_at FROM chat_groups
             WHERE group_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((title, placement, project, created_at)) = head else {
        return Ok(None);
    };
    let mut statement = conn.prepare_cached(
        "SELECT m.position, m.conversation_id, m.command_id, m.label, m.harness, m.model,
             m.effort, m.state, m.failure, c.worktree_id, c.archived_at
         FROM chat_group_members m
         LEFT JOIN conversations c ON c.conversation_id = m.conversation_id
         WHERE m.group_id = ?1 ORDER BY m.position",
    )?;
    let rows = statement.query_map(params![id.to_string()], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
            row.get(5)?,
            row.get(6)?,
            row.get(7)?,
            row.get(8)?,
            row.get(9)?,
            row.get(10)?,
        ))
    })?;
    let mut members = Vec::new();

    for row in rows {
        let row: MemberRow = row?;

        if live_only && row.10.is_some() {
            continue;
        }

        members.push(member_of(row)?);
    }

    Ok(Some(ChatGroupView {
        group_id: id,
        title,
        placement: GroupPlacement::parse(&placement)
            .ok_or_else(|| OpError::Persistence(format!("stored placement {placement} unknown")))?,
        project_id: project
            .map(|text| parse_uuid(&text).map(ProjectId))
            .transpose()?,
        created_at,
        members,
    }))
}

fn member_of(row: MemberRow) -> Result<GroupMemberView, OpError> {
    let (position, chat, command, label, harness, model, effort, state, failure, worktree, _) = row;

    Ok(GroupMemberView {
        position,
        conversation_id: ConversationId(parse_uuid(&chat)?),
        command_id: zenro_contract::ids::CommandId(parse_uuid(&command)?),
        label,
        harness: parse_harness(&harness)?,
        model,
        effort,
        state: GroupMemberState::parse(&state)
            .ok_or_else(|| OpError::Persistence(format!("stored member state {state} unknown")))?,
        failure,
        worktree_id: worktree
            .map(|text| parse_uuid(&text).map(WorktreeId))
            .transpose()?,
    })
}
