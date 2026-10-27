#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::accounts::say;
use support::flow::create_conversation;
use support::handoff::{pick_fresh, start};

#[tokio::test]
async fn a_fresh_session_never_reuses_the_parked_process_that_holds_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let fresh = pick_fresh(&client, chat, "claude").await;

    assert_eq!(fresh.status, 200, "{}", fresh.body);

    say(&client, chat, "two").await;

    let starts = agents.claude.starts();

    assert_eq!(agents.claude.warm_starts(), vec![false, false]);
    assert!(!starts[1].resume, "a fresh session is not a resume");
    assert_ne!(starts[0].native_session_id, starts[1].native_session_id);
}
