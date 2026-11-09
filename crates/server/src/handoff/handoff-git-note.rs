use std::path::Path;

use markhor_contract::ids::ConversationId;
use rusqlite::params;

use crate::git::repo::{current_branch, uncommitted};
use crate::handoff::changes::git_text;
use crate::op_error::OpError;
use crate::store::handle::Store;

/* none: not a repo or git failed; the brief goes without it */
pub async fn git_note(store: &Store, chat: ConversationId) -> Result<Option<String>, OpError> {
    let cwd: String = store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                params![chat.to_string()],
                |row| row.get(0),
            )?)
        })
        .await?;
    let dir = Path::new(&cwd);
    let branch = match current_branch(dir).await {
        Ok(branch) => branch,
        Err(error) => {
            tracing::debug!(%chat, %error, "no git state for the brief");

            return Ok(None);
        }
    };

    match uncommitted(dir).await {
        Ok(count) => Ok(Some(git_text(branch.as_deref(), count))),
        Err(error) => {
            tracing::debug!(%chat, %error, "no git state for the brief");

            Ok(None)
        }
    }
}
