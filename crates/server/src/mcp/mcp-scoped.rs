use rusqlite::{Connection, Transaction};

use crate::mcp::attach::require_tools_on;
use crate::mcp::sessions::{McpScope, McpSessions};
use crate::op_error::OpError;
use crate::store::handle::Store;

/* tools-on is checked in the same transaction as the body, so no call forgets it */
pub async fn read_in_scope<T, F>(
    store: &Store,
    sessions: &McpSessions,
    scope: McpScope,
    body: F,
) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&mut Connection) -> Result<T, OpError> + Send + 'static,
{
    let sessions = sessions.clone();

    store
        .read(move |conn| {
            require_tools_on(conn, &sessions, scope)?;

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
                require_tools_on(tx, &sessions, scope)?;

                body(tx)
            },
            after_commit,
        )
        .await
}
