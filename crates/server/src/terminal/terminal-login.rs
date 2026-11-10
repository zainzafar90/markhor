use std::path::Path;

use markhor_contract::terminal::OpenTerminal;

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::terminal::env::{EnvSpec, shell_env};
use crate::terminal::open::check_size;
use crate::terminal::pty::Launch;
use crate::terminal::registry::{OpenSpec, Opened, Terminals};
use crate::terminal::sign_in::sign_in_chat;

/* a login shell that no chat owns */
pub async fn open_login_terminal(
    terminals: &Terminals,
    store: &Store,
    data_dir: &Path,
    (owner, body): (&str, OpenTerminal),
) -> Result<Opened, OpError> {
    check_size(body.cols, body.rows)?;

    let folder = data_dir.join("cli-sign-in");

    tokio::fs::create_dir_all(&folder).await.map_err(|error| {
        tracing::warn!(class = ?error.kind(), "sign-in folder not created");

        OpError::Persistence("the sign-in folder could not be created".to_owned())
    })?;

    let started_at = store.read(|conn| now(conn)).await?;
    let config = terminals.config();
    let env = shell_env(
        config.env.clone(),
        &EnvSpec {
            project_root: folder.to_string_lossy().into_owned(),
            folder: folder.to_string_lossy().into_owned(),
            origin: sign_in_chat().to_string(),
        },
    );

    terminals
        .open(OpenSpec {
            id: body.terminal_id,
            conversation: sign_in_chat(),
            owner: owner.to_owned(),
            started_at,
            launch: Launch {
                shell: config.shell.clone(),
                args: vec!["-l".into()],
                folder,
                env,
                hidden: Vec::new(),
                cols: body.cols,
                rows: body.rows,
            },
        })
        .await
}

#[cfg(test)]
#[path = "terminal-login-tests.rs"]
mod tests;
