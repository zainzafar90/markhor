#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::context_window::ContextFill;
use markhor_contract::ids::{CommandId, ConversationId, RunId};

use crate::attachment::test_kit::chat;
use crate::conversation::model_activity::note_model_activity;
use crate::rebuild::projections::rebuild_projections;
use crate::run::context::record_context;
use crate::run::record::RunScope;
use crate::store::handle::Store;
use crate::store::open::DATABASE_FILE;

type Reading = (Option<String>, Option<i64>);

async fn reading(store: &Store, id: ConversationId) -> Reading {
    store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT last_model_at, context_tokens FROM conversations WHERE conversation_id = ?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .await
        .unwrap()
}

async fn fresh() -> (tempfile::TempDir, Store, ConversationId) {
    let data = tempfile::tempdir().unwrap();
    let store = Store::open(&data.path().join(DATABASE_FILE)).await.unwrap();
    let id = ConversationId::new_v7();

    store
        .write(move |tx| {
            chat(tx, id);

            Ok(())
        })
        .await
        .unwrap();

    (data, store, id)
}

#[tokio::test]
async fn a_chat_that_never_ran_reads_unknown() {
    let (_data, store, id) = fresh().await;

    assert_eq!(reading(&store, id).await, (None, None));
}

#[tokio::test]
async fn a_context_reading_records_its_time_and_size() {
    let (_data, store, id) = fresh().await;

    store
        .write(move |tx| note_model_activity(tx, id, "2026-11-15T01:00:00Z", Some(120_000)))
        .await
        .unwrap();

    assert_eq!(
        reading(&store, id).await,
        (Some("2026-11-15T01:00:00Z".to_owned()), Some(120_000))
    );
}

#[tokio::test]
async fn a_compaction_without_a_size_leaves_the_size_unknown() {
    let (_data, store, id) = fresh().await;

    store
        .write(move |tx| {
            note_model_activity(tx, id, "2026-11-15T01:00:00Z", Some(120_000))?;
            note_model_activity(tx, id, "2026-11-15T02:00:00Z", None)
        })
        .await
        .unwrap();

    assert_eq!(
        reading(&store, id).await,
        (Some("2026-11-15T02:00:00Z".to_owned()), None)
    );
}

#[tokio::test]
async fn rebuilding_from_the_journal_restores_the_reading() {
    let (data, store, id) = fresh().await;
    let scope = RunScope {
        meta: store.meta(),
        conversation_id: id,
        command_id: CommandId::new_v7(),
        run_id: RunId::new_v7(),
    };
    let fill = ContextFill {
        used_tokens: 88_000,
        window_tokens: None,
    };

    store
        .write(move |tx| record_context(tx, &scope, fill))
        .await
        .unwrap();

    let before = reading(&store, id).await;

    assert_eq!(before.1, Some(88_000));

    drop(store);
    rebuild_projections(data.path()).unwrap();

    let after = reading(
        &Store::open(&data.path().join(DATABASE_FILE)).await.unwrap(),
        id,
    )
    .await;

    assert_eq!(after, before);
}

#[tokio::test]
async fn the_chat_summary_carries_the_reading_and_omits_it_before_any_run() {
    use crate::conversation::list::list_conversations;

    let (_data, store, id) = fresh().await;
    let summary = |list: markhor_contract::block::ConversationList| list.conversations[0].clone();
    let before = summary(list_conversations(&store, false, false).await.unwrap());

    assert_eq!((before.last_model_at, before.context_tokens), (None, None));

    store
        .write(move |tx| note_model_activity(tx, id, "2026-11-15T01:00:00Z", Some(61_000)))
        .await
        .unwrap();

    let after = summary(list_conversations(&store, false, false).await.unwrap());

    assert_eq!(after.last_model_at.as_deref(), Some("2026-11-15T01:00:00Z"));
    assert_eq!(after.context_tokens, Some(61_000));
}
