use std::path::Path;

use markhor_adapter_fake::{FakeAdapter, Point, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::mcp_server_state::McpConnection;
use serde_json::json;

use crate::support::client::Client;
use crate::support::flow::{send_new, wait_status};
use crate::support::mcp_client::McpClient;
use crate::support::workspace::{make_repo, new_chat, open_project};

/* one live tool call; journal holds mcp.tool_called */
pub async fn mcp_flow(client: &Client, adapter: &FakeAdapter, home: &Path) {
    let repo = make_repo(&home.join("mcp-site"));
    let project = open_project(client, &repo).await;
    let switch = format!("/v1/projects/{project}/agent-tools");

    assert_eq!(
        client
            .post(&switch, &json!({ "enabled": true }))
            .await
            .status,
        200
    );

    let (chat, _) = new_chat(client, project, "in_folder").await;

    adapter.push_script(
        Script::new()
            .session()
            .mcp_server("github", McpConnection::Connected)
            .text("lead ")
            .barrier(Point::MidStream)
            .completed(),
    );
    adapter.barriers().arm(Point::MidStream);

    let command = send_new(client, chat, "mcp flow").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let attach = adapter
        .starts()
        .into_iter()
        .find(|request| request.conversation_id == chat)
        .and_then(|request| request.spawn.mcp)
        .expect("the run got agent tools");
    let mcp = McpClient::at(&attach.url, attach.token.reveal());

    mcp.ok("whoami", json!({})).await;
    adapter.barriers().release(Point::MidStream);
    wait_status(client, chat, command, CommandStatus::Completed).await;
}
