use std::path::Path;
use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{create_conversation, page, send_new, wait_status};
use crate::support::recovery::database;
use crate::support::rewind::shown;
use crate::support::server::TestServer;

/* a chat starts on Claude; Codex and OpenCode stand beside it */
pub struct Agents {
    pub claude: Arc<FakeAdapter>,
    pub codex: Arc<FakeAdapter>,
    pub opencode: Arc<FakeAdapter>,
}

pub fn start(dir: &Path) -> (TestServer, Agents) {
    let agents = Agents {
        claude: FakeAdapter::new(Barriers::new()),
        codex: FakeAdapter::new(Barriers::new()),
        opencode: FakeAdapter::new(Barriers::new()),
    };
    let server = TestServer::start_harnesses(
        dir,
        vec![
            (Harness::Claude, agents.claude.clone()),
            (Harness::Codex, agents.codex.clone()),
            (Harness::Opencode, agents.opencode.clone()),
        ],
    );

    (server, agents)
}

pub async fn switch_to(client: &Client, chat: ConversationId, body: Value) -> HttpReply {
    client
        .post(&format!("/v1/conversations/{chat}/agent"), &body)
        .await
}

/* the client's own view of the newest user message, like the rewind dialog */
pub async fn pick(client: &Client, chat: ConversationId, harness: &str) -> HttpReply {
    let last = shown(client, chat).await;

    switch_to(
        client,
        chat,
        json!({ "harness": harness, "fresh": false, "last_ordinal": last }),
    )
    .await
}

pub async fn pick_fresh(client: &Client, chat: ConversationId, harness: &str) -> HttpReply {
    let last = shown(client, chat).await;

    switch_to(
        client,
        chat,
        json!({ "harness": harness, "fresh": true, "last_ordinal": last }),
    )
    .await
}

pub async fn preview(client: &Client, chat: ConversationId) -> Value {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/handoff"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub async fn say(client: &Client, chat: ConversationId, text: &str) -> CommandId {
    let command = send_new(client, chat, text).await;

    wait_status(client, chat, command, CommandStatus::Completed).await;

    command
}

pub async fn dividers(client: &Client, chat: ConversationId) -> Vec<Block> {
    let mut found: Vec<Block> = page(client, chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::AgentSwitch { .. }))
        .collect();

    found.sort_by_key(|block| block.ordinal);

    found
}

/* the text the divider's View brief reads */
pub async fn brief_of(client: &Client, divider: &Block) -> Option<String> {
    let BlockKind::AgentSwitch { facts } = &divider.kind else {
        return None;
    };
    let blob = facts.brief_blob_id.as_ref()?;
    let reply = client.get(&format!("/v1/blobs/{}", blob.0)).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    Some(reply.body)
}

/* the shown user messages and dividers, oldest first */
pub async fn transcript(client: &Client, chat: ConversationId) -> Vec<String> {
    let mut blocks = page(client, chat).await.blocks;

    blocks.sort_by_key(|block| block.ordinal);
    blocks
        .iter()
        .filter(|block| block.rewound.is_none())
        .filter_map(|block| match &block.kind {
            BlockKind::UserText { text, .. } => Some(format!("user:{text}")),
            BlockKind::AgentSwitch { facts } => Some(format!(
                "switch:{}:{:?}",
                facts.agent.as_str(),
                facts.switch_kind
            )),
            _ => None,
        })
        .collect()
}

pub fn scripted_reply(text: &str) -> Script {
    Script::new().session().text(text).completed()
}

/* a fresh-session pick and its first turn, for the event goldens */
pub async fn handoff_flow(client: &Client) {
    let chat = create_conversation(client).await;

    say(client, chat, "first").await;
    assert_eq!(pick_fresh(client, chat, "fake").await.status, 200);
    say(client, chat, "second").await;
}

/* the stopped server's runs matching `unknown` go back to unknown, then it starts again */
pub fn restart_unknown(dir: &Path, agents: &Agents, unknown: &str, unseen: &str) -> TestServer {
    let db = database(dir);

    db.execute(unknown, []).unwrap();
    db.execute(unseen, []).unwrap();

    TestServer::start_harnesses(
        dir,
        vec![
            (Harness::Claude, agents.claude.clone()),
            (Harness::Codex, agents.codex.clone()),
            (Harness::Opencode, agents.opencode.clone()),
        ],
    )
}
