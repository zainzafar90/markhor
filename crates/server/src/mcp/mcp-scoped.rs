use rusqlite::{Connection, Transaction};

use crate::mcp::attach::require_tools_on;
use crate::mcp::project_tools::ToolGroup;
use crate::mcp::sessions::{McpScope, McpSessions};
use crate::op_error::OpError;
use crate::store::handle::Store;

/* tools-on checked in body's transaction; no call skips */
pub async fn read_in_scope<T, F>(
    store: &Store,
    sessions: &McpSessions,
    scope: McpScope,
    group: ToolGroup,
    body: F,
) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&mut Connection) -> Result<T, OpError> + Send + 'static,
{
    let sessions = sessions.clone();

    store
        .read(move |conn| {
            require_tools_on(conn, &sessions, scope, group)?;

            body(conn)
        })
        .await
}

pub async fn write_in_scope<T, F>(
    store: &Store,
    sessions: &McpSessions,
    scope: McpScope,
    body: F,
) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&Transaction<'_>) -> Result<T, OpError> + Send + 'static,
{
    write_in_scope_then(store, sessions, scope, body, |_| ()).await
}

/* `after_commit` runs even if the caller is dropped */
pub async fn write_in_scope_then<T, F, A>(
    store: &Store,
    sessions: &McpSessions,
    scope: McpScope,
    body: F,
    after_commit: A,
) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&Transaction<'_>) -> Result<T, OpError> + Send + 'static,
    A: FnOnce(&T) + Send + 'static,
{
    let sessions = sessions.clone();

    store
        .write_then(
            move |tx| {
                require_tools_on(tx, &sessions, scope, ToolGroup::Chat)?;

                body(tx)
            },
            after_commit,
        )
        .await
}
