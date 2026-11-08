#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::reply::ErrorCode;
use serde_json::json;

use support::agent_update::{slow_success, start, world};
use support::devices::{as_device, error_of, guest_device};

#[tokio::test]
async fn a_guest_device_cannot_start_an_agent_update_but_can_read_it() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let guest = as_device(
        &world.server,
        &guest_device(&world.server, &client, "").await.token,
    );
    let refused = guest.post("/v1/agents/codex/update", &json!({})).await;

    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(error_of(&refused), ErrorCode::OwnerOnly);
    assert_eq!(guest.get("/v1/agents").await.status, 200);
    assert_eq!(start(&client).await.status, 202);
}
