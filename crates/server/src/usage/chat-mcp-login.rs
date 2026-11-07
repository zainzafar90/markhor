use std::path::PathBuf;
use std::sync::Arc;

use markhor_contract::adapter::ProbeError;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::{LoginDone, McpConnection, McpLoginAsk, McpServerState};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, params};

use crate::account::spawn::config_dir;
use crate::account::store::stored_account;
use crate::composer::chat_commands::chat_agent;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::probe_deadline::answer_within;
use crate::server_app::App;
use crate::usage::chat_mcp::chat_mcp_servers;

pub fn web_url(url: &str) -> Result<String, OpError> {
    let lower = url.to_ascii_lowercase();

    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err(OpError::invalid(
            "the agent returned a sign-in link that is not a web URL",
        ));
    }

    Ok(url.to_owned())
}

fn probe_failure(error: ProbeError) -> OpError {
    match error {
        ProbeError::Unsupported => OpError::rejected(
            ErrorCode::Unsupported,
            "this agent cannot start MCP sign-in from here",
        ),
        ProbeError::Unavailable(reason) => OpError::rejected(ErrorCode::RateLimited, reason),
        ProbeError::Failed(reason) => {
            OpError::invalid(format!("MCP sign-in did not start: {reason}"))
        }
    }
}

/* the chat's account folder and native thread */
pub fn chat_login_session(
    conn: &Connection,
    id: ConversationId,
) -> Result<(Option<PathBuf>, Option<String>), OpError> {
    let (account, thread): (Option<String>, Option<String>) = conn.query_row(
        "SELECT account_id, resume_session_id FROM conversations WHERE conversation_id = ?1",
        params![id.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    Ok((config_dir(conn, stored_account(account)?)?, thread))
}

/* a stale NeedsAuth list is not trusted */
pub fn signed_in_state(states: &[McpServerState], server: &str) -> McpServerState {
    let found = states
        .iter()
        .find(|known| known.name == server && known.state != McpConnection::NeedsAuth);

    McpServerState {
        name: server.to_owned(),
        state: found.map_or(McpConnection::Pending, |known| known.state),
    }
}

pub fn record_signed_in(
    conn: &Connection,
    meta: crate::store::open::EnvironmentMeta,
    id: ConversationId,
    state: McpServerState,
) -> Result<(), OpError> {
    let event = NewEvent {
        conversation_id: id,
        run_id: None,
        command_id: None,
        event: Event::RunMcpServer(state),
    };

    append(conn, meta, &now(conn)?, event).map(|_| ())
}

/* journal the fresh state, retire the warm process */
fn on_signed_in(app: &Arc<App>, id: ConversationId, server: &str) -> LoginDone {
    let app = Arc::clone(app);
    let server = server.to_owned();

    Box::new(move |states| {
        tokio::spawn(async move {
            let fresh = signed_in_state(&states, &server);
            let meta = app.store.meta();

            if let Err(error) = app
                .store
                .write(move |tx| record_signed_in(tx, meta, id, fresh))
                .await
            {
                tracing::warn!(%error, "MCP sign-in state not stored");
            }

            app.warm.release(id, None).await;
        });
    })
}

pub async fn chat_mcp_login(
    app: &Arc<App>,
    id: ConversationId,
    server: &str,
) -> Result<String, OpError> {
    let reported = app
        .store
        .read(move |conn| chat_mcp_servers(conn, id))
        .await?;
    let Some(known) = reported.iter().find(|known| known.name == server) else {
        return Err(OpError::not_found("this chat has no such MCP server"));
    };

    if known.state != McpConnection::NeedsAuth {
        return Err(OpError::invalid("this MCP server does not need sign-in"));
    }

    let (harness, agent, cwd) = app.store.read(move |conn| chat_agent(conn, id)).await?;
    let adapter = match agent {
        Some(_) => None,
        None => app.submit.adapters.get(harness).cloned(),
    };
    let Some(adapter) = adapter else {
        return Err(probe_failure(ProbeError::Unsupported));
    };
    let (config_dir, thread) = app
        .store
        .read(move |conn| chat_login_session(conn, id))
        .await?;
    let reply = adapter.start_mcp_login(McpLoginAsk {
        cwd: &cwd,
        config_dir: config_dir.as_deref(),
        thread: thread.as_deref(),
        server,
        done: on_signed_in(app, id, server),
    });
    let url = answer_within(reply, "MCP sign-in")
        .await
        .map_err(probe_failure)?;

    web_url(&url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fresh_state_ignores_a_stale_needs_sign_in() {
        let list = |state| {
            vec![McpServerState {
                name: "a".to_owned(),
                state,
            }]
        };

        assert_eq!(
            signed_in_state(&list(McpConnection::Connected), "a").state,
            McpConnection::Connected
        );
        assert_eq!(
            signed_in_state(&list(McpConnection::NeedsAuth), "a").state,
            McpConnection::Pending
        );
        assert_eq!(signed_in_state(&[], "a").state, McpConnection::Pending);
    }

    #[test]
    fn only_web_urls_pass() {
        assert!(web_url("https://auth.example/a?b=1").is_ok());
        assert!(web_url("HTTP://localhost:1455/auth").is_ok());
        assert!(web_url("javascript:alert(1)").is_err());
        assert!(web_url("file:///etc/passwd").is_err());
        assert!(web_url("").is_err());
    }
}
