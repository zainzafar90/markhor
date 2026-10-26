use rusqlite::Connection;
use zenro_contract::chat_group::{ChatGroupList, ChatGroupView, MIN_GROUP_TARGETS};
use zenro_contract::ids::GroupId;

use crate::command::receipt::parse_uuid;
use crate::fan_out::view::{HeadRow, MEMBER_COLUMNS, member_of, read_member, view_of};
use crate::op_error::OpError;
use crate::store::handle::Store;

const MAX_GROUPS: usize = 200;

/* open groups with two or more members still shown */
pub async fn list_groups(store: &Store) -> Result<ChatGroupList, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            let groups = open_groups(conn)?;

            Ok(ChatGroupList {
                environment_id: meta.environment_id,
                groups,
            })
        })
        .await
}

/* one read: the newest open groups with their members whose chat is not archived */
fn open_groups(conn: &Connection) -> Result<Vec<ChatGroupView>, OpError> {
    let mut statement = conn.prepare_cached(&format!(
        "SELECT g.group_id, g.title, g.placement, g.project_id, g.created_at, {MEMBER_COLUMNS}
         FROM (SELECT group_id, title, placement, project_id, created_at FROM chat_groups
               WHERE kept_conversation_id IS NULL
               ORDER BY created_at DESC, group_id DESC LIMIT ?1) g
         JOIN chat_group_members m ON m.group_id = g.group_id
         LEFT JOIN conversations c ON c.conversation_id = m.conversation_id
         WHERE c.archived_at IS NULL
         ORDER BY g.created_at DESC, g.group_id DESC, m.position"
    ))?;
    let rows = statement.query_map([MAX_GROUPS], |row| {
        let head: HeadRow = (row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);

        Ok((row.get::<_, String>(0)?, head, read_member(row, 5)?))
    })?;
    let mut groups: Vec<ChatGroupView> = Vec::new();

    for row in rows {
        let (id, head, member) = row?;
        let id = GroupId(parse_uuid(&id)?);
        let member = member_of(member)?;

        match groups.last_mut() {
            Some(last) if last.group_id == id => last.members.push(member),
            _ => groups.push(view_of(id, head, vec![member])?),
        }
    }

    groups.retain(|group| group.members.len() >= MIN_GROUP_TARGETS);

    Ok(groups)
}
