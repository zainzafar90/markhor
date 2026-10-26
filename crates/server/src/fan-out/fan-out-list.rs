use rusqlite::Connection;
use zenro_contract::chat_group::{ChatGroupList, MIN_GROUP_TARGETS};
use zenro_contract::ids::GroupId;

use crate::command::receipt::parse_uuid;
use crate::fan_out::view::group_view;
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

fn open_groups(
    conn: &Connection,
) -> Result<Vec<zenro_contract::chat_group::ChatGroupView>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT group_id FROM chat_groups WHERE kept_conversation_id IS NULL
         ORDER BY created_at DESC, group_id DESC LIMIT ?1",
    )?;
    let ids = statement.query_map([MAX_GROUPS], |row| row.get::<_, String>(0))?;
    let mut groups = Vec::new();

    for id in ids {
        let id = GroupId(parse_uuid(&id?)?);

        if let Some(view) = group_view(conn, id, true)?
            && view.members.len() >= MIN_GROUP_TARGETS
        {
            groups.push(view);
        }
    }

    Ok(groups)
}
