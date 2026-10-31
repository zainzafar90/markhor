#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::event::EventEnvelope;
use markhor_contract::worktree_edit::FolderChanged;
use rusqlite::params;

use crate::rebuild::event::replay_event;
use crate::worktree::folder::change_folder;
use crate::worktree::move_test_world::world;

#[tokio::test]
async fn folder_divider_survives_history_reload_and_journal_replay() {
    let world = world().await;
    let chat = world.chat;
    let meta = world.ctx.store.meta();
    let change = FolderChanged {
        previous_cwd: world.folder.to_str().unwrap().into(),
        cwd: world.project.to_str().unwrap().into(),
        worktree_id: None,
    };
    let expected = format!("Moved from {} to {}", change.previous_cwd, change.cwd);

    world
        .ctx
        .store
        .write(move |tx| change_folder(tx, meta, chat, change))
        .await
        .unwrap();

    let (live, replayed, count) = world.ctx.store.write(move |tx| {
        let live: (String, i64, String) = tx.query_row(
            "SELECT block_id, ordinal, text FROM blocks WHERE conversation_id = ?1 AND kind = 'notice'",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        let text: String = tx.query_row(
            "SELECT envelope FROM journal WHERE conversation_id = ?1 AND type = 'conversation.folder_changed'",
            params![chat.to_string()], |row| row.get(0),
        )?;
        let envelope: EventEnvelope = serde_json::from_str(&text)?;

        assert_eq!(live.0, format!("folder:{}", envelope.seq));
        tx.execute("DELETE FROM blocks WHERE conversation_id = ?1", params![chat.to_string()])?;
        tx.execute("UPDATE conversations SET next_ordinal = 1 WHERE conversation_id = ?1", params![chat.to_string()])?;
        replay_event(tx, envelope.clone())?;
        replay_event(tx, envelope)?;

        let replayed: (String, i64, String) = tx.query_row(
            "SELECT block_id, ordinal, text FROM blocks WHERE conversation_id = ?1 AND kind = 'notice'",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        let count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM blocks WHERE conversation_id = ?1", params![chat.to_string()], |row| row.get(0),
        )?;

        Ok((live, replayed, count))
    }).await.unwrap();

    assert_eq!(live.2, expected);
    assert_eq!(live, replayed);
    assert_eq!(count, 1, "replayed folder dividers are idempotent");
}
