use markhor_contract::ids::ConversationId;
use tempfile::TempDir;

use crate::store::handle::Store;

const TURNS: [u64; 3] = [1, 3, 5];

async fn held_chat() -> (TempDir, Store, ConversationId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("turns.sqlite3"))
        .await
        .unwrap();
    let chat = ConversationId::new_v7();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness)
                 VALUES (?1, 't', '/', 'm', 's', '2026-01-01T00:00:00Z', 'fake')",
                [chat.to_string()],
            )?;

            for ordinal in TURNS {
                tx.execute(
                    "INSERT INTO blocks (conversation_id, ordinal, block_id, kind)
                     VALUES (?1, ?2, ?3, 'user_text')",
                    rusqlite::params![chat.to_string(), ordinal, format!("b{ordinal}")],
                )?;
            }

            Ok(())
        })
        .await
        .unwrap();
    store.turn_cache().fill(
        chat,
        TURNS.map(|o| (o, false)).to_vec(),
        store.turn_cache().epoch(chat),
    );

    (dir, store, chat)
}

async fn run(store: &Store, sql: &'static str) {
    store
        .write(move |tx| Ok(tx.execute_batch(sql)?))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_user_turn_row_inserted_extends_the_held_list() {
    let (_dir, store, chat) = held_chat().await;

    run(&store, "INSERT INTO blocks (conversation_id, ordinal, block_id, kind) SELECT conversation_id, 7, 'b7', 'user_text' FROM conversations").await;

    let turns = store.turn_cache().read(chat, <[_]>::to_vec).unwrap();

    assert_eq!(turns.last(), Some(&(7, false)));
}

#[tokio::test]
async fn a_row_that_is_not_a_user_turn_leaves_the_list_alone() {
    let (_dir, store, chat) = held_chat().await;
    let epoch = store.turn_cache().epoch(chat);

    run(&store, "INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text) SELECT conversation_id, 6, 'a6', 'assistant_text', 'x' FROM conversations").await;
    run(
        &store,
        "UPDATE blocks SET text = text || 'more' WHERE block_id = 'a6'",
    )
    .await;

    assert!(store.turn_cache().holds(chat));
    assert_eq!(store.turn_cache().epoch(chat), epoch);
}

#[tokio::test]
async fn archiving_moving_or_deleting_the_chat_drops_its_list() {
    for sql in [
        "UPDATE conversations SET archived_at = '2026-01-02T00:00:00Z'",
        "DELETE FROM blocks; DELETE FROM conversations",
    ] {
        let (_dir, store, chat) = held_chat().await;

        run(&store, sql).await;

        assert!(!store.turn_cache().holds(chat), "{sql}");
    }
}

#[tokio::test]
async fn a_turn_that_changes_ordinal_or_is_removed_drops_the_list() {
    for sql in [
        "UPDATE blocks SET ordinal = -ordinal WHERE block_id = 'b3'",
        "UPDATE blocks SET rewind_id = 'r' WHERE block_id = 'b3'",
        "DELETE FROM blocks WHERE block_id = 'b3'",
    ] {
        let (_dir, store, chat) = held_chat().await;

        run(&store, sql).await;

        assert!(!store.turn_cache().holds(chat), "{sql}");
    }
}

#[tokio::test]
async fn a_failed_write_changes_nothing() {
    let (_dir, store, chat) = held_chat().await;
    let failed = store
        .write(move |tx| {
            tx.execute_batch("DELETE FROM blocks WHERE block_id = 'b3'")?;

            Err::<(), _>(crate::op_error::OpError::invalid("rolled back"))
        })
        .await;

    assert!(failed.is_err());
    assert!(store.turn_cache().holds(chat));
    assert_eq!(store.turn_cache().read(chat, <[_]>::len), Some(3));
}
