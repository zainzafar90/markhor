use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::chat_group::{
    ChatGroupView, GroupMemberState, GroupMemberView, GroupPlacement,
};
use zenro_contract::ids::{ConversationId, GroupId, ProjectId, WorktreeId};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::fan_out::plan::{Plan, PlannedTarget};
use crate::op_error::OpError;

pub struct StoredGroup {
    pub fingerprint: String,
    pub kept: Option<ConversationId>,
}

pub fn find_group(conn: &Connection, id: GroupId) -> Result<Option<StoredGroup>, OpError> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT fingerprint, kept_conversation_id FROM chat_groups WHERE group_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    row.map(|(fingerprint, kept)| {
        Ok(StoredGroup {
            fingerprint,
            kept: kept
                .map(|text| parse_uuid(&text).map(ConversationId))
                .transpose()?,
        })
    })
    .transpose()
}

pub fn insert_group(
    conn: &Connection,
    id: GroupId,
    plan: &Plan,
    placement: GroupPlacement,
    project: Option<ProjectId>,
    at: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO chat_groups (group_id, fingerprint, title, placement, project_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id.to_string(),
            plan.fingerprint,
            plan.group_title,
            placement.as_str(),
            project.map(|project| project.to_string()),
            at
        ],
    )?;

    Ok(())
}

pub fn member_state(
    conn: &Connection,
    group: GroupId,
    position: usize,
) -> Result<Option<GroupMemberState>, OpError> {
    let text: Option<String> = conn
        .query_row(
            "SELECT state FROM chat_group_members WHERE group_id = ?1 AND position = ?2",
            params![group.to_string(), position],
            |row| row.get(0),
        )
        .optional()?;

    text.map(|text| {
        GroupMemberState::parse(&text)
            .ok_or_else(|| OpError::Persistence(format!("stored member state {text} is unknown")))
    })
    .transpose()
}

/* a started member never goes back to failed */
pub fn save_member(
    conn: &Connection,
    group: GroupId,
    position: usize,
    planned: &PlannedTarget,
    failure: Option<&str>,
) -> Result<(), OpError> {
    let target = &planned.target;
    let state = if failure.is_some() {
        GroupMemberState::Failed
    } else {
        GroupMemberState::Started
    };

    conn.execute(
        "INSERT INTO chat_group_members (group_id, position, conversation_id, command_id, label,
             harness, model, effort, state, failure)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT (group_id, position) DO UPDATE
         SET state = excluded.state, failure = excluded.failure
         WHERE chat_group_members.state = 'failed'",
        params![
            group.to_string(),
            position,
            target.conversation_id.to_string(),
            target.command_id.to_string(),
            planned.label,
            target.harness.as_str(),
            target.model,
            target.effort,
            state.as_str(),
            failure
        ],
    )?;

    Ok(())
}

pub fn other_group_of(conn: &Connection, chat: ConversationId) -> Result<Option<GroupId>, OpError> {
    let found: Option<String> = conn
        .query_row(
            "SELECT group_id FROM chat_group_members WHERE conversation_id = ?1",
            params![chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    found.map(|text| parse_uuid(&text).map(GroupId)).transpose()
}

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
