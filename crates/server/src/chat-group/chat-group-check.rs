use markhor_contract::chat_group::{CreateChatGroup, GroupMemberState};
use markhor_contract::project::Project;
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, params};

use crate::chat_group::plan::Plan;
use crate::chat_group::rows::{find_group, member_state, other_group_of};
use crate::chat_group::start::create_body;
use crate::conversation::existing::{find_existing, replay};
use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::store::open::EnvironmentMeta;

/* per target: still to start, and whether its chat exists */
pub struct Pending {
    pub position: usize,
    pub chat_exists: bool,
}

pub struct Checked {
    pub replayed: bool,
    pub project: Option<Project>,
    pub pending: Vec<Pending>,
}

pub fn conflict() -> OpError {
    OpError::rejected(
        ErrorCode::GroupIdConflict,
        "group_id was already used with a different request",
    )
}

/* reads only; the transaction checks again */
pub fn check_group(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &CreateChatGroup,
    plan: &Plan,
) -> Result<Checked, OpError> {
    let existing = find_group(conn, body.group_id)?;

    if let Some(group) = &existing
        && group.fingerprint != plan.fingerprint
    {
        return Err(conflict());
    }

    if existing.as_ref().is_some_and(|group| group.kept.is_some()) {
        return Err(OpError::invalid("this group was already resolved"));
    }

    let project = match body.project_id {
        None => None,
        Some(id) => match find_project(conn, id)? {
            Some(stored) if !stored.removed => Some(stored.project),
            _ => return Err(OpError::not_found("project not found")),
        },
    };
    let mut pending = Vec::new();

    for (position, planned) in plan.targets.iter().enumerate() {
        if member_state(conn, body.group_id, position)? == Some(GroupMemberState::Started) {
            continue;
        }

        let chat = planned.target.conversation_id;

        if other_group_of(conn, chat)?.is_some_and(|other| other != body.group_id) {
            return Err(OpError::invalid("a chat is already in another group"));
        }

        let chat_exists = find_existing(conn, chat)?.is_some();

        if chat_exists {
            check_adoptable(conn, meta, body, plan, position)?;
        }

        pending.push(Pending {
            position,
            chat_exists,
        });
    }

    Ok(Checked {
        replayed: existing.is_some(),
        project,
        pending,
    })
}

/* same body as its create, and no message yet */
fn check_adoptable(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &CreateChatGroup,
    plan: &Plan,
    position: usize,
) -> Result<(), OpError> {
    let planned = &plan.targets[position];
    let chat = planned.target.conversation_id;

    replay(
        conn,
        meta,
        &create_body(body, planned),
        planned.target.harness,
    )
    .map_err(|_| OpError::invalid("the open chat does not match the group's project or mode"))?;

    let commands: i64 = conn.query_row(
        "SELECT COUNT(*) FROM command_states WHERE conversation_id = ?1",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    if commands > 0 {
        return Err(OpError::invalid(
            "a chat that already has messages cannot join a group",
        ));
    }

    Ok(())
}
