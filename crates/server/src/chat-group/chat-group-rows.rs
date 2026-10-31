use markhor_contract::chat_group::{GroupMemberState, GroupPlacement};
use markhor_contract::ids::{ConversationId, GroupId, ProjectId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::chat_group::plan::{Plan, PlannedTarget};
use crate::command::receipt::parse_uuid;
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
