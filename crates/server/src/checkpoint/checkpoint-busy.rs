use std::path::Path;

use zenro_contract::ids::ConversationId;

use crate::op_error::OpError;
use crate::store::handle::Store;

#[derive(Debug, PartialEq, Eq)]
pub struct BusyChat {
    pub conversation_id: ConversationId,
    pub title: String,
}

/* the one answer to "is a run active in this folder"; same, inside or above */
pub async fn active_run_sharing_folder(
    store: &Store,
    folder: &Path,
) -> Result<Option<BusyChat>, OpError> {
    let folder = folder.to_path_buf();

    store
        .read(move |conn| {
            let mut statement = conn.prepare_cached(
                "SELECT DISTINCT c.conversation_id, c.title, c.cwd FROM command_states a
                 JOIN conversations c ON c.conversation_id = a.conversation_id
                 WHERE a.status IN ('dispatching', 'running')",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;

            for row in rows {
                let (id, title, cwd) = row?;

                if shares_folder(&folder, Path::new(&cwd)) {
                    let conversation_id = ConversationId(crate::command::receipt::parse_uuid(&id)?);

                    return Ok(Some(BusyChat {
                        conversation_id,
                        title,
                    }));
                }
            }

            Ok(None)
        })
        .await
}

/* by whole path parts, so /a/app never matches /a/app-two */
pub fn shares_folder(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

#[cfg(test)]
#[path = "checkpoint-busy-tests.rs"]
mod tests;
