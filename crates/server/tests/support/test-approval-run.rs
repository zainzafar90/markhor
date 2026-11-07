use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::BlockKind;
use markhor_contract::ids::{ApprovalId, ConversationId};

use crate::support::approval::{ask, wait_approval};
use crate::support::client::Client;
use crate::support::flow::{create_conversation, page, send_new};
use crate::support::server::TestServer;

pub fn branching_turn(rememberable: bool) -> Script {
    let allow = Script::new().text("ran it").completed();
    let deny = Script::new().text("refused").completed();
    let turn = Script::new().session().text("before");

    match rememberable {
        true => turn.approval_rememberable(ask("a1"), allow, deny),
        false => turn.approval(ask("a1"), allow, deny),
    }
}

pub struct Asked {
    _dir: tempfile::TempDir,
    _server: TestServer,
    pub adapter: Arc<FakeAdapter>,
    pub client: Client,
    pub conversation: ConversationId,
    pub command: markhor_contract::ids::CommandId,
    pub approval_id: ApprovalId,
}

pub async fn asked(rememberable: bool) -> Asked {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(branching_turn(rememberable));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "needs a tool").await;
    let approval_id = wait_approval(&client, conversation).await;

    Asked {
        _dir: dir,
        _server: server,
        adapter,
        client,
        conversation,
        command,
        approval_id,
    }
}

pub async fn texts(client: &Client, conversation: ConversationId) -> Vec<String> {
    page(client, conversation)
        .await
        .blocks
        .into_iter()
        .rev()
        .map(|block| match block.kind {
            BlockKind::AssistantText { text } => text,
            BlockKind::Approval { status, .. } => format!("approval:{status:?}"),
            _ => String::new(),
        })
        .filter(|label| !label.is_empty())
        .collect()
}
