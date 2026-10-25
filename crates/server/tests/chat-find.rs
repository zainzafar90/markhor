#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use zenro_adapter_fake::{Barriers, FakeAdapter, Script};
use zenro_contract::chat_find::ChatFindResults;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::ConversationId;
use zenro_contract::timeline::{TimelineTurns, TurnPreview};

use support::client::Client;
use support::flow::{create_conversation, page, send_new, wait_status};
use support::server::TestServer;

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

async fn find(client: &Client, conversation: ConversationId, q: &str) -> ChatFindResults {
    let reply = client
        .get(&format!(
            "/v1/conversations/{conversation}/find?q={}",
            encode(q)
        ))
        .await;

    assert_eq!(reply.status, 200, "{q}: {}", reply.body);

    reply.json()
}

fn pairs(found: &ChatFindResults) -> Vec<(u64, u32)> {
    found
        .ordinals
        .iter()
        .copied()
        .zip(found.counts.iter().copied())
        .collect()
}

async fn finished(client: &Client, conversation: ConversationId, text: &str) {
    let command = send_new(client, conversation, text).await;

    wait_status(client, conversation, command, CommandStatus::Completed).await;
}

fn reply_script(text: &str) -> Script {
    Script::new()
        .session()
        .reasoning("thinking about the flaky drain")
        .text(text)
        .tool_call("t1", "Bash", r#"{"command":"cargo test flaky"}"#)
        .tool_result("t1", false, "test flaky_drain ... FAILED")
        .completed()
}

#[tokio::test]
async fn find_lists_every_match_oldest_first_with_counts_but_not_thinking() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(reply_script("The Flaky test, flaky again."));
    adapter.push_script(reply_script("Fixed it."));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let other = create_conversation(&client).await;

    finished(&client, chat, "why is the queue test flaky").await;
    finished(&client, chat, "and now?").await;
    finished(&client, other, "flaky elsewhere").await;

    let found = find(&client, chat, "FLAKY").await;
    let blocks = page(&client, chat).await.blocks;
    /* the page is newest first */
    let ordinal_of = |prefix: &str| {
        blocks
            .iter()
            .rev()
            .filter(|block| block.block_id.0.starts_with(prefix))
            .map(|block| block.ordinal)
            .collect::<Vec<_>>()
    };
    let users = ordinal_of("cmd:");
    let replies = ordinal_of("txt:");
    let tools = ordinal_of("tool:");

    assert_eq!(
        pairs(&found),
        [(users[0], 1), (replies[0], 2), (tools[0], 2), (tools[1], 2)]
    );
    assert_eq!(
        found.newest_ordinal,
        blocks.iter().map(|b| b.ordinal).max().unwrap()
    );
    assert!(!found.truncated);
    assert!(
        find(&client, chat, "thinking about")
            .await
            .ordinals
            .is_empty()
    );
}

#[tokio::test]
async fn find_is_a_phrase_of_plain_words_never_syntax() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    finished(
        &client,
        chat,
        r#"say "a" OR * to the queue, then the queue drains"#,
    )
    .await;

    assert_eq!(
        find(&client, chat, r#""a" OR *"#).await.counts,
        [1, 1],
        "prompt and echo"
    );
    assert_eq!(find(&client, chat, "the queue").await.counts, [2, 2]);
    assert!(find(&client, chat, "drains queue").await.counts.is_empty());
    assert!(find(&client, chat, "**").await.counts.is_empty());
    assert_eq!(
        find(&client, chat, "dra").await.counts,
        [1, 1],
        "last word is a prefix"
    );
    assert!(
        find(&client, chat, "rains").await.counts.is_empty(),
        "words start at a word"
    );
}

#[tokio::test]
async fn find_rejects_bad_input_and_unknown_chats() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let long = "x".repeat(201);
    let unknown = ConversationId(uuid::Uuid::now_v7());

    for path in [
        format!("/v1/conversations/{chat}/find?q={long}"),
        format!("/v1/conversations/{chat}/find?q=%20"),
        format!("/v1/conversations/{chat}/find?q=a&limit=3"),
        format!("/v1/conversations/{chat}/turns?slots=0"),
        format!("/v1/conversations/{chat}/turns/x/preview"),
    ] {
        assert_eq!(client.get(&path).await.status, 400, "{path}");
    }

    for path in [
        format!("/v1/conversations/{unknown}/find?q=a"),
        format!("/v1/conversations/{unknown}/turns?slots=5"),
        format!("/v1/conversations/{chat}/turns/1/preview"),
    ] {
        assert_eq!(client.get(&path).await.status, 404, "{path}");
    }
}

#[tokio::test]
async fn turns_group_to_the_slots_and_preview_shows_prompt_and_reply_opening() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    for turn in 0..5 {
        adapter.push_script(reply_script(&format!(
            "Reply {turn}. {}",
            "word ".repeat(80)
        )));
    }

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    for turn in 0..5 {
        finished(&client, chat, &format!("prompt {turn}")).await;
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
