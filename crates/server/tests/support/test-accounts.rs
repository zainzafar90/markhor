use std::path::Path;
use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::account::AccountList;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use crate::support::agent_cli::{Fakes, server};
use crate::support::client::{Client, HttpReply};
use crate::support::flow::{create_conversation, send_new, wait_status};
use crate::support::handoff::switch_to;
use crate::support::rewind::shown;
use crate::support::server::TestServer;

/* signed in only where folder holds marker */
const CLAUDE_BODY: &str = r#"case "$1" in
--version) echo '2.1.310 (Claude Code)';;
auth) if [ -e "$CLAUDE_CONFIG_DIR/signed-in" ]; then echo '{"loggedIn":true,"email":"work@example.com"}'; else echo '{"loggedIn":false}'; fi;;
esac"#;

pub struct World {
    pub server: TestServer,
    pub claude: Arc<FakeAdapter>,
    pub codex: Arc<FakeAdapter>,
    pub cli: Fakes,
}

/* fake agents and CLIs only; nothing real runs */
pub fn start(dir: &Path) -> World {
    let claude = FakeAdapter::new(Barriers::new());
    let codex = FakeAdapter::new(Barriers::new());

    start_with(dir, claude, codex)
}

/* the same fake agents again, after a crash */
pub fn start_with(dir: &Path, claude: Arc<FakeAdapter>, codex: Arc<FakeAdapter>) -> World {
    let cli = Fakes::new(dir);

    cli.install("claude", CLAUDE_BODY);

    let config = cli.config(Vec::new());
    let server = server(
        dir,
        &[
            (Harness::Claude, claude.clone()),
            (Harness::Codex, codex.clone()),
        ],
        config,
    );

    World {
        server,
        claude,
        codex,
        cli,
    }
}

pub async fn add(client: &Client, harness: &str, label: &str) -> HttpReply {
    client
        .post(
            "/v1/accounts",
            &json!({ "harness": harness, "label": label }),
        )
        .await
}

pub async fn added(client: &Client, harness: &str, label: &str) -> Value {
    let reply = add(client, harness, label).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    reply.value()["account"].clone()
}

pub async fn rename(client: &Client, id: &str, label: &str) -> HttpReply {
    client
        .send(
            "PUT",
            &format!("/v1/accounts/{id}"),
            &[],
            Some(&json!({ "label": label }).to_string()),
        )
        .await
}

pub async fn remove(client: &Client, id: &str) -> HttpReply {
    client
        .post(&format!("/v1/accounts/{id}/remove"), &json!({}))
        .await
}

pub async fn accounts(client: &Client, refresh: bool) -> AccountList {
    let reply = client.get(&format!("/v1/accounts?refresh={refresh}")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

/* held until background probes finish */
pub async fn accounts_settled(client: &Client) -> AccountList {
    let reply = client.get("/v1/accounts?settled=true").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

pub async fn pick_account(
    client: &Client,
    chat: ConversationId,
    harness: &str,
    account: Option<&str>,
) -> HttpReply {
    let last = shown(client, chat).await;
    let mut body = json!({ "harness": harness, "fresh": false, "last_ordinal": last });

    if let Some(account) = account {
        body["account"] = json!(account);
    }

    switch_to(client, chat, body).await
}

pub async fn chat_on(client: &Client, harness: &str, account: &str) -> ConversationId {
    let chat = create_conversation(client).await;
    let reply = pick_account(client, chat, harness, Some(account)).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    chat
}

pub async fn fork_first_turn(client: &Client, chat: ConversationId) -> ConversationId {
    let copy = ConversationId::new_v7();
    let first = crate::support::flow::page(client, chat)
        .await
        .blocks
        .into_iter()
        .find(|block| {
            matches!(
                block.kind,
                markhor_contract::block::BlockKind::UserText { .. }
            )
        })
        .unwrap();
    let reply = crate::support::rewind::fork(client, chat, copy, &first.block_id.0).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    copy
}

pub async fn say(client: &Client, chat: ConversationId, text: &str) {
    let command = send_new(client, chat, text).await;

    wait_status(
        client,
        chat,
        command,
        markhor_contract::command::CommandStatus::Completed,
    )
    .await;
}
