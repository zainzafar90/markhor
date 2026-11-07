use markhor_contract::adapter::ProbeError;
use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::McpConnection;
use markhor_contract::reply::ErrorCode;

use crate::composer::chat_commands::chat_agent;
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

pub async fn chat_mcp_login(
    app: &App,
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
    let reply = adapter.start_mcp_login(&cwd, server);
    let url = answer_within(reply, "MCP sign-in")
        .await
        .map_err(probe_failure)?;

    web_url(&url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_urls_pass() {
        assert!(web_url("https://auth.example/a?b=1").is_ok());
        assert!(web_url("HTTP://localhost:1455/auth").is_ok());
        assert!(web_url("javascript:alert(1)").is_err());
        assert!(web_url("file:///etc/passwd").is_err());
        assert!(web_url("").is_err());
    }
}
