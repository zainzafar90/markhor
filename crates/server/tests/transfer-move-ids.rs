#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::flow::create_conversation;
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::move_world;

#[tokio::test]
async fn moving_to_the_machine_it_is_on_is_refused_before_a_transfer_exists() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let chat = create_conversation(&hub).await;
    let body = json!({
        "transfer_id": ConversationId::new_v7(), "conversation_id": chat,
        "source": local(), "target": local()
    });
    let refused = hub.post("/v1/transfers", &body).await;

    assert_eq!(refused.status, 422, "{}", refused.body);
    assert_eq!(refused.value()["error"], "move_refused");
}

#[tokio::test]
async fn a_resent_start_returns_the_first_move_and_a_reused_id_for_another_chat_is_a_conflict() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let chat = create_conversation(&hub).await;
    let other = create_conversation(&hub).await;
    let (transfer, first) = start_move(&hub, chat, local(), peer("mac")).await;
    let again = json!({
        "transfer_id": transfer, "conversation_id": chat, "source": local(), "target": peer("mac")
    });
    let replay = hub.post("/v1/transfers", &again).await;

    assert_eq!(replay.status, 200, "{}", replay.body);
    assert_eq!(replay.value()["replayed"], true);
    assert_eq!(
        replay.value()["target_conversation_id"],
        first["target_conversation_id"]
    );

    let reused = json!({
        "transfer_id": transfer, "conversation_id": other, "source": local(), "target": peer("mac")
    });
    let conflict = hub.post("/v1/transfers", &reused).await;

    assert_eq!(conflict.status, 409, "{}", conflict.body);
    assert_eq!(conflict.value()["error"], "transfer_id_conflict");
    wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;
}
