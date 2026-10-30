#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::search::{SearchHitKind, SearchResults};

use support::client::{Client, HttpReply};
use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

const SEARCHED: &str = "('user_text', 'assistant_text', 'tool')";

const LITERAL: &str = r#"see NEAR(alpha beta) col:value "quoted" star* OR -minus ^caret"#;

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

async fn search(client: &Client, query: &str) -> HttpReply {
    client.get(&format!("/v1/search?{query}")).await
}

async fn hits(client: &Client, q: &str, extra: &str) -> SearchResults {
    let reply = search(client, &format!("q={}{extra}", encode(q))).await;

    assert_eq!(reply.status, 200, "{q}: {}", reply.body);

    reply.json()
}

async fn finished(client: &Client, conversation: ConversationId, text: &str) {
    let command = send_new(client, conversation, text).await;

    wait_status(client, conversation, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn search_finds_user_assistant_and_tool_text_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let long_tail = "padding ".repeat(80);

    adapter.push_script(
        Script::new()
            .session()
            .text("The flaky test ")
            .text(&format!("was a race in the drain. {long_tail}"))
            .tool_call("t1", "Bash", r#"{"command":"cargo test"}"#)
            .tool_result("t1", false, "test queue_pause ... FAILED")
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let first = create_conversation(&client).await;
    let second = create_conversation(&client).await;

    finished(&client, first, "why is the queue test flaky").await;
    finished(&client, second, "unrelated lunch plans").await;

    let found = hits(&client, "flaky", "").await;
    let kinds: Vec<SearchHitKind> = found.hits.iter().map(|hit| hit.kind).collect();

    assert_eq!(found.query, "flaky");
    assert_eq!(
        kinds,
        vec![SearchHitKind::AssistantText, SearchHitKind::UserText]
    );
    assert!(found.hits[0].ordinal > found.hits[1].ordinal);
    assert!(found.hits.iter().all(|hit| hit.conversation_id == first));
    assert!(found.hits[0].snippet.chars().count() <= 200);
    assert!(
        found.hits[0]
            .snippet
            .starts_with("The flaky test was a race")
    );

    let tool = hits(&client, "queue_pause FAIL", "").await;

    assert_eq!(tool.hits.len(), 1);
    assert_eq!(tool.hits[0].kind, SearchHitKind::Tool);

    assert_eq!(hits(&client, "fla dra", "").await.hits.len(), 1, "prefixes");
    assert!(
        hits(&client, "flaky lunch", "").await.hits.is_empty(),
        "all words"
    );

    let scoped = format!("&conversation_id={first}&limit=1");

    assert!(hits(&client, "lunch", &scoped).await.hits.is_empty());
    assert_eq!(hits(&client, "queue", &scoped).await.hits.len(), 1);
    assert_eq!(hits(&client, "queue", "").await.hits.len(), 2);
}

#[tokio::test]
async fn fts_syntax_in_the_query_is_literal_text() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;

    finished(&client, conversation, LITERAL).await;

    for q in [
        "NEAR(alpha",
        "col:value",
        r#""quoted""#,
        r#"quo""#,
        "star*",
        "OR -minus",
        "^caret",
        "beta)",
    ] {
        let found = hits(&client, q, "").await;

        assert!(!found.hits.is_empty(), "{q} should match literally");
    }

    for q in ["NOT", "AND", "*", "\"", ":", "NEAR(", "(", ")"] {
        hits(&client, q, "").await;
    }

    assert!(hits(&client, "col:nothing", "").await.hits.is_empty());
}

#[tokio::test]
async fn bad_search_requests_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let long = "x".repeat(201);

    for (query, code) in [
        (String::new(), 400),
        ("q=%20%20".to_owned(), 400),
        (format!("q={long}"), 400),
        ("q=ok&limit=0".to_owned(), 400),
        ("q=ok&limit=51".to_owned(), 400),
        ("q=ok&limit=many".to_owned(), 400),
        ("q=ok&conversation_id=nope".to_owned(), 400),
        ("q=ok&sort=old".to_owned(), 400),
        (
            format!("q=ok&conversation_id={}", ConversationId::new_v7()),
            404,
        ),
    ] {
        let reply = search(&client, &query).await;

        assert_eq!(reply.status, code, "{query}: {}", reply.body);
        assert_ne!(
            reply.json::<ErrorReply>().error,
            ErrorCode::PersistenceFailed
        );
    }

    assert_eq!(search(&client, "q=ok&limit=50").await.status, 200);
}

#[tokio::test]
async fn the_index_moves_with_block_writes_and_rollbacks() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;

    finished(&client, conversation, "streamed reply").await;
    server.stop();

    let mut conn = rusqlite::Connection::open(dir.path().join("markhor.sqlite3")).unwrap();
    let count = |conn: &rusqlite::Connection, sql: &str| -> i64 {
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    let searchable = format!("SELECT COUNT(*) FROM blocks WHERE kind IN {SEARCHED}");
    let indexed = "SELECT COUNT(*) FROM block_search";
    let echo = "SELECT COUNT(*) FROM block_search WHERE block_search MATCH 'echo'";

    assert_eq!(count(&conn, &searchable), count(&conn, indexed));
    assert_eq!(count(&conn, echo), 1, "appended text is indexed");

    let tx = conn.transaction().unwrap();

    tx.execute(
        "UPDATE blocks SET text = 'gone' WHERE kind = 'assistant_text'",
        [],
    )
    .unwrap();
    assert_eq!(count(&tx, echo), 0, "same transaction sees the update");
    tx.rollback().unwrap();
    assert_eq!(count(&conn, echo), 1, "rollback restores the index");
}
