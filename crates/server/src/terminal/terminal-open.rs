use std::path::PathBuf;

use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::{MAX_COLS, MAX_ROWS, OpenTerminal};
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::folder::chat_folder;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::secrets::project_env::project_env;
use crate::store::handle::Store;
use crate::terminal::env::{EnvSpec, shell_env};
use crate::terminal::pty::Launch;
use crate::terminal::registry::{OpenSpec, Opened, Terminals};

pub fn check_size(cols: u16, rows: u16) -> Result<(), OpError> {
    if (1..=MAX_COLS).contains(&cols) && (1..=MAX_ROWS).contains(&rows) {
        return Ok(());
    }

    Err(OpError::invalid(format!(
        "a terminal is 1 to {MAX_COLS} columns by 1 to {MAX_ROWS} rows"
    )))
}

struct ChatPlace {
    folder: PathBuf,
    project_root: String,
    has_project: bool,
    started_at: String,
}

pub async fn open_terminal(
    terminals: &Terminals,
    store: &Store,
    folders: &crate::dispatch::folder_locks::FolderLocks,
    conversation: ConversationId,
    owner: &str,
    body: OpenTerminal,
) -> Result<Opened, OpError> {
    folders
        .in_turn(async {
            folders.require_no_holders()?;

            open_admitted(terminals, store, conversation, owner, body).await
        })
        .await
}

async fn open_admitted(
    terminals: &Terminals,
    store: &Store,
    conversation: ConversationId,
    owner: &str,
    body: OpenTerminal,
) -> Result<Opened, OpError> {
    check_size(body.cols, body.rows)?;

    let place = store
        .read(move |conn| chat_place(conn, conversation))
        .await?;

    if !place.folder.is_dir() {
        return Err(OpError::rejected(
            ErrorCode::PathNotFound,
            "this chat's folder is gone",
        ));
    }

    let config = terminals.config();
    let project_env = match place.has_project {
        true => project_env(&place.project_root).await?,
        false => Default::default(),
    };
    let mut env = shell_env(
        config.env.clone(),
        &EnvSpec {
            project_root: place.project_root,
            folder: place.folder.to_string_lossy().into_owned(),
            origin: conversation.to_string(),
        },
    );

    env.extend(project_env.pairs().map(|(n, v)| (n.into(), v.into())));

    terminals
        .open(OpenSpec {
            id: body.terminal_id,
            conversation,
            owner: owner.to_owned(),
            started_at: place.started_at,
            launch: Launch {
                shell: config.shell.clone(),
                args: vec!["-l".into()],
                folder: place.folder,
                env,
                hidden: project_env.hidden().to_vec(),
                cols: body.cols,
                rows: body.rows,
            },
        })
        .await
}

fn chat_place(conn: &Connection, conversation: ConversationId) -> Result<ChatPlace, OpError> {
    crate::worktree::move_state::require_settled(conn, conversation)?;

    let folder = chat_folder(conn, conversation)?;
    let archived: Option<bool> = conn
        .query_row(
            "SELECT archived_at IS NOT NULL FROM conversations WHERE conversation_id = ?1",
            params![conversation.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    if archived != Some(false) {
        return Err(OpError::invalid("this chat is archived"));
    }

    Ok(ChatPlace {
        has_project: folder.project.is_some(),
        project_root: folder
            .project
            .map(|(_, path)| path)
            .unwrap_or_else(|| folder.cwd.clone()),
        folder: PathBuf::from(folder.cwd),
        started_at: now(conn)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_outside_the_screen_limits_are_refused() {
        assert!(check_size(80, 24).is_ok());
        assert!(check_size(MAX_COLS, MAX_ROWS).is_ok());

        for (cols, rows) in [(0, 24), (80, 0), (MAX_COLS + 1, 24), (80, MAX_ROWS + 1)] {
            assert!(check_size(cols, rows).is_err(), "{cols}x{rows}");
        }
    }
}
