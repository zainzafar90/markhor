use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use super::*;
use crate::store::handle::Store;

fn chat(conn: &Connection, harness: &str, native: &str, resume: Option<&str>) -> ConversationId {
    let id = ConversationId::new_v7();

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, resume_session_id, last_activity_at, harness)
         VALUES (?1, 'chat', '/tmp', 'default', ?2, ?3, 'now', ?4)",
        params![id.to_string(), native, resume, harness],
    )
    .unwrap();

    id
}

#[tokio::test]
async fn one_lookup_matches_every_listed_session_to_its_chat() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let ids: Vec<String> = ["a", "b", "c", "d"].map(str::to_owned).to_vec();
    let (born, resumed, other) = store
        .write(|tx| {
            Ok((
                chat(tx, "fake", "a", None),
                chat(tx, "fake", "own-id", Some("b")),
                chat(tx, "claude", "c", None),
            ))
        })
        .await
        .unwrap();
    let found = store
        .read(move |conn| chats_for(conn, Harness::Fake, &ids))
        .await
        .unwrap();

    assert_eq!(found, [Some(born), Some(resumed), None, None]);
    assert_ne!(Some(other), found[2]);
}

#[tokio::test]
async fn an_empty_page_asks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let found = store
        .read(|conn| chats_for(conn, Harness::Fake, &[]))
        .await
        .unwrap();

    assert!(found.is_empty());
}
