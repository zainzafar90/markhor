#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::timeline::{TimelineTurns, TurnPreview};

use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn turns_group_to_the_slots_and_preview_shows_prompt_and_reply_opening() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    for turn in 0..5 {
        let reply = format!("Reply {turn}. {}", "word ".repeat(80));

        adapter.push_script(Script::new().session().text(&reply).completed());
    }

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    for turn in 0..5 {
        let command = send_new(&client, chat, &format!("prompt {turn}")).await;

        wait_status(&client, chat, command, CommandStatus::Completed).await;
    }

    let turns: TimelineTurns = client
        .get(&format!("/v1/conversations/{chat}/turns?slots=2"))
        .await
        .json();
    let counts: Vec<u32> = turns.groups.iter().map(|group| group.turns).collect();

    assert_eq!(turns.turns, 5);
    assert_eq!(counts, [3, 2]);

    let last = turns.last_ordinal;
    let preview: TurnPreview = client
        .get(&format!("/v1/conversations/{chat}/turns/{last}/preview"))
        .await
        .json();
    let reply = preview.reply.unwrap();

    assert_eq!(preview.prompt, "prompt 4");
    assert!(reply.starts_with("Reply 4. word"));
    assert!(reply.chars().count() <= 200 && reply.ends_with('…'));
}
