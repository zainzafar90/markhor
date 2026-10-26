use rusqlite::{Connection, OptionalExtension, Row, params};
use zenro_contract::chat_group::{
    ChatGroupView, GroupMemberState, GroupMemberView, GroupPlacement,
};
use zenro_contract::ids::{ConversationId, GroupId, ProjectId, WorktreeId};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::op_error::OpError;

/* ten columns, read by read_member; conversations is aliased c */
pub const MEMBER_COLUMNS: &str = "m.position, m.conversation_id, m.command_id, m.label,
    m.harness, m.model, m.effort, m.state, m.failure, c.worktree_id";

pub type MemberRow = (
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
);

pub type HeadRow = (String, String, Option<String>, String);

pub fn read_member(row: &Row<'_>, first: usize) -> rusqlite::Result<MemberRow> {
    Ok((
        row.get(first)?,
        row.get(first + 1)?,
        row.get(first + 2)?,
        row.get(first + 3)?,
        row.get(first + 4)?,
        row.get(first + 5)?,
        row.get(first + 6)?,
        row.get(first + 7)?,
        row.get(first + 8)?,
        row.get(first + 9)?,
    ))
}

pub fn group_view(conn: &Connection, id: GroupId) -> Result<Option<ChatGroupView>, OpError> {
    let head: Option<HeadRow> = conn
        .query_row(
            "SELECT title, placement, project_id, created_at FROM chat_groups
             WHERE group_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some(head) = head else {
        return Ok(None);
    };
    let mut statement = conn.prepare_cached(&format!(
        "SELECT {MEMBER_COLUMNS}
         FROM chat_group_members m
         LEFT JOIN conversations c ON c.conversation_id = m.conversation_id
         WHERE m.group_id = ?1 ORDER BY m.position"
    ))?;
    let rows = statement.query_map(params![id.to_string()], |row| read_member(row, 0))?;
    let mut members = Vec::new();

    for row in rows {
        members.push(member_of(row?)?);
    }

    Ok(Some(view_of(id, head, members)?))
}

pub fn view_of(
    id: GroupId,
    (title, placement, project, created_at): HeadRow,
    members: Vec<GroupMemberView>,
) -> Result<ChatGroupView, OpError> {
    Ok(ChatGroupView {
        group_id: id,
        title,
        placement: GroupPlacement::parse(&placement)
            .ok_or_else(|| OpError::Persistence(format!("stored placement {placement} unknown")))?,
        project_id: project
            .map(|text| parse_uuid(&text).map(ProjectId))
            .transpose()?,
        created_at,
        members,
    })
}

pub fn member_of(row: MemberRow) -> Result<GroupMemberView, OpError> {
    let (position, chat, command, label, harness, model, effort, state, failure, worktree) = row;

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
