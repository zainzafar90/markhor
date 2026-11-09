#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::Connection;

use support::bookmark::block_id;
use support::flow::create_conversation;
use support::handoff::{pick, say, scripted_reply, start};
use support::recovery::database;
use support::rewind::{rewind, shown};

fn owner_of(conn: &Connection, session: &str) -> Option<String> {
    conn.query_row(
        "SELECT conversation_id FROM native_session_owners WHERE native_session_id = ?1",
        [session],
        |row| row.get(0),
    )
    .ok()
}

fn forget_owners(conn: &Connection, chat: ConversationId) {
    conn.execute(
        "DELETE FROM native_session_owners WHERE conversation_id = ?1",
        [chat.to_string()],
    )
    .unwrap();
}

#[tokio::test]
async fn switching_back_to_an_old_session_claims_it() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let session = agents.claude.starts()[0].native_session_id.0.clone();

    pick(&client, chat, "codex").await;
    forget_owners(&database(dir.path()), chat);
    pick(&client, chat, "claude").await;

    assert_eq!(
        owner_of(&database(dir.path()), &session),
        Some(chat.to_string())
    );
    server.stop();
}

#[tokio::test]
async fn a_rewind_that_returns_to_an_old_session_claims_it() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();
    say(&client, chat, "one").await;

    let session = agents.claude.starts()[0].native_session_id.0.clone();

    pick(&client, chat, "codex").await;

    let second = say(&client, chat, "two").await;
    let expected = shown(&client, chat).await;

    forget_owners(&database(dir.path()), chat);

    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        owner_of(&database(dir.path()), &session),
        Some(chat.to_string())
    );
    server.stop();
}

#[tokio::test]
async fn a_lost_resume_restart_owns_the_fresh_session() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(scripted_reply("reply one"));
    say(&client, chat, "one").await;
    agents.claude.push_script(
        Script::new()
            .step(Step::Emit(AdapterEvent::ResumeLost))
            .end(TurnEndStatus::Failed, Some("the agent's session is gone")),
    );
    say(&client, chat, "two").await;

    let fresh = agents.claude.starts().pop().unwrap().native_session_id.0;

    assert_eq!(
        owner_of(&database(dir.path()), &fresh),
        Some(chat.to_string())
    );
    server.stop();
}
