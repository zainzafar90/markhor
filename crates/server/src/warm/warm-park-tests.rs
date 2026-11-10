use std::time::Instant;

use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId, RunId};

use crate::mcp::sessions::McpScope;
use crate::warm::policy::{WarmEntry, WarmFingerprint};
use crate::warm::reaper::tests::{parked_request, warm_chats};

#[tokio::test]
async fn a_release_right_after_publishing_leaves_no_live_token() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, _fake) = warm_chats(dir.path()).await;
    let chat = ConversationId::new_v7();
    let scope = McpScope {
        conversation_id: chat,
        run_id: RunId::new_v7(),
        project_id: ProjectId::new_v7(),
        generation: 0,
        session: 0,
    };

    warm.mcp.open("127.0.0.1:4321".parse().unwrap());
    warm.mcp.mint(scope, 0).unwrap().unwrap();

    let entry = WarmEntry {
        fingerprint: WarmFingerprint::of(Harness::Fake, &parked_request(chat)),
        parked_at: Instant::now(),
        generation: 1,
        process: None,
    };

    warm.publish(chat, entry);
    warm.release(chat, None).await;

    assert_eq!(warm.mcp.live_tokens(), 0);
}
