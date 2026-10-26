use std::path::Path;

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::ConversationId;

use crate::support::client::Client;
use crate::support::flow::{create_conversation, send_new, wait_status};
use crate::support::server::TestServer;
use crate::support::transfer_moves::{local, peer, start_move, wait_move};
use crate::support::transfer_world::pair_peer;

/* a chat goes to a second machine and comes back: every move event, through the routes */
pub async fn transfer_flow(client: &Client, hub: &TestServer, root: &Path) {
    let mac = TestServer::start(&root.join("move-mac"), FakeAdapter::new(Barriers::new()));

    pair_peer(root, hub, "mac", &mac);

    let chat = create_conversation(client).await;
    let command = send_new(client, chat, "carry this over").await;

    wait_status(client, chat, command, CommandStatus::Completed).await;

    let (there, started) = start_move(client, chat, local(), peer("mac")).await;
    let done = wait_move(client, there, &["committed", "failed"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let on_mac: ConversationId =
        serde_json::from_value(started["target_conversation_id"].clone()).unwrap();
    let (back, _) = start_move(client, on_mac, peer("mac"), local()).await;
    let returned = wait_move(client, back, &["committed", "failed"]).await;

    assert_eq!(returned["state"], "committed", "{returned}");
    mac.stop();
}
