/* ported from T3 Code (MIT): packages/provider-acp-registry/src/server/auth.ts */
use std::ffi::OsString;
use std::path::Path;

use markhor_adapter_acp::{AcpAgentSpec, Timeouts, terminal_command, terminal_login};
use markhor_contract::ids::ConversationId;
use markhor_contract::terminal::OpenSignInTerminal;
use uuid::Uuid;

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::terminal::open::check_size;
use crate::terminal::pty::Launch;
use crate::terminal::registry::{OpenSpec, Opened, Terminals};

/* no chat owns a sign-in terminal */
pub fn sign_in_chat() -> ConversationId {
    ConversationId(Uuid::nil())
}

pub async fn open_sign_in_terminal(
    terminals: &Terminals,
    store: &Store,
    spec: &AcpAgentSpec,
    data_dir: &Path,
    (owner, body): (&str, OpenSignInTerminal),
) -> Result<Opened, OpError> {
    check_size(body.cols, body.rows)?;

    let folder = data_dir.join("acp-sign-in").join(spec.id.as_str());

    tokio::fs::create_dir_all(&folder).await.map_err(|error| {
        tracing::warn!(class = ?error.kind(), "sign-in folder not created");

        OpError::Persistence("the sign-in folder could not be created".to_owned())
    })?;

    let login = terminal_login(
        spec,
        &folder,
        Timeouts::default(),
        body.method_id.as_deref(),
    )
    .await
    .map_err(OpError::invalid)?;
    let command = terminal_command(spec, &login, |name| std::env::var(name).ok());
    let started_at = store.read(|conn| now(conn)).await?;
    let mut env: Vec<(OsString, OsString)> = command
        .env
        .into_iter()
        .map(|(name, value)| (name.into(), value.into()))
        .collect();

    env.retain(|(name, _)| name != "TERM");
    env.push(("TERM".into(), "xterm-256color".into()));

    terminals
        .open(OpenSpec {
            id: body.terminal_id,
            conversation: sign_in_chat(),
            owner: owner.to_owned(),
            started_at,
            launch: Launch {
                shell: command.program,
                args: command.args.into_iter().map(OsString::from).collect(),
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
#[path = "terminal-sign-in-tests.rs"]
mod tests;
