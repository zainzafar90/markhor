#![allow(clippy::unwrap_used, clippy::expect_used)]

use rusqlite::params;

use crate::worktree::move_local::move_to_local;
use crate::worktree::move_test_world::world;
use crate::worktree::reconcile::reconcile_at_boot;

#[tokio::test]
async fn boot_completes_local_move_after_removed_folder_and_failed_commit() {
    let world = world().await;

    std::fs::write(world.folder.join("README.md"), "survives crash\n").unwrap();
    world
        .ctx
        .store
        .write(|tx| {
            tx.execute_batch(
                "CREATE TRIGGER fail_move_commit BEFORE UPDATE OF cwd ON conversations
             BEGIN SELECT RAISE(ABORT, 'injected move commit failure'); END;",
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let result = move_to_local(&world.ctx, world.chat).await;

    assert!(result.is_err());
    assert!(!world.folder.exists());
    assert_eq!(
        std::fs::read_to_string(world.project.join("README.md")).unwrap(),
        "survives crash\n"
    );

    world
        .ctx
        .store
        .write(|tx| {
            tx.execute_batch("DROP TRIGGER fail_move_commit")?;

            Ok(())
        })
        .await
        .unwrap();
    reconcile_at_boot(world.ctx.clone()).await;
    reconcile_at_boot(world.ctx.clone()).await;

    let (chat, id) = (world.chat, world.id);
    let (cwd, state, events) = world.ctx.store.read(move |conn| {
        let cwd: String = conn.query_row(
            "SELECT cwd FROM conversations WHERE conversation_id = ?1",
            params![chat.to_string()], |row| row.get(0),
        )?;
        let state: String = conn.query_row(
            "SELECT state FROM worktrees WHERE worktree_id = ?1",
            params![id.to_string()], |row| row.get(0),
        )?;
        let events: i64 = conn.query_row(
            "SELECT COUNT(*) FROM journal WHERE conversation_id = ?1 AND type = 'conversation.folder_changed'",
            params![chat.to_string()], |row| row.get(0),
        )?;

        Ok((cwd, state, events))
    }).await.unwrap();

    assert_eq!(cwd, world.project.to_str().unwrap());
    assert_eq!(state, "removed");
    assert_eq!(events, 1, "restart recovery is idempotent");
}

#[tokio::test]
async fn failed_move_intent_commit_changes_no_files() {
    let world = world().await;

    std::fs::write(world.folder.join("README.md"), "source remains\n").unwrap();
    world
        .ctx
        .store
        .write(|tx| {
            tx.execute_batch(
                "CREATE TRIGGER fail_move_intent BEFORE INSERT ON pending_worktree_moves
             BEGIN SELECT RAISE(ABORT, 'injected intent failure'); END;",
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let result = move_to_local(&world.ctx, world.chat).await;

    assert!(result.is_err());
    assert!(world.folder.exists());
    assert_eq!(
        std::fs::read_to_string(world.folder.join("README.md")).unwrap(),
        "source remains\n"
    );
    assert_eq!(
        std::fs::read_to_string(world.project.join("README.md")).unwrap(),
        "hello\n"
    );
}

#[tokio::test]
async fn upgrading_v45_adds_durable_move_intents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("markhor.sqlite3");
    let store = crate::store::handle::Store::open(&path).await.unwrap();

    drop(store);

    let conn = rusqlite::Connection::open(&path).unwrap();

    conn.execute_batch(
        "DROP TABLE abandoned_commands;
         DROP INDEX blocks_run_ends;
         DROP TABLE pending_worktree_moves;
         UPDATE environment SET schema_version = 45;",
    )
    .unwrap();
    drop(conn);

    let store = crate::store::handle::Store::open(&path).await.unwrap();
    let version = store
        .read(|conn| {
            let version: i64 =
                conn.query_row("SELECT schema_version FROM environment", [], |row| {
                    row.get(0)
                })?;
            let pending: i64 =
                conn.query_row("SELECT COUNT(*) FROM pending_worktree_moves", [], |row| {
                    row.get(0)
                })?;

            assert_eq!(pending, 0);

            Ok(version)
        })
        .await
        .unwrap();

    assert_eq!(version, crate::store::schema::SCHEMA_VERSION);
}

#[tokio::test]
async fn transferred_move_recovers_even_when_partial_source_directory_remains() {
    let world = world().await;
    let (chat, target, source) = (
        world.chat,
        world.project.to_str().unwrap().to_owned(),
        world.folder.clone(),
    );
    let record = world
        .ctx
        .store
        .read(move |conn| crate::worktree::row::find_worktree(conn, world.id))
        .await
        .unwrap()
        .unwrap();

    std::fs::write(world.project.join("README.md"), "safely transferred\n").unwrap();
    std::fs::remove_file(source.join("README.md")).unwrap();
    std::fs::write(source.join("after-crash.txt"), "preserve remainder\n").unwrap();
    world
        .ctx
        .store
        .write(move |tx| {
            crate::worktree::move_state::prepare(tx, chat, &record, &target)?;
            crate::worktree::move_state::transferred(tx, chat)
        })
        .await
        .unwrap();
    crate::worktree::move_recover::recover_pending(&world.ctx)
        .await
        .unwrap();

    let cwd = world
        .ctx
        .store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                params![chat.to_string()],
                |row| row.get::<_, String>(0),
            )?)
        })
        .await
        .unwrap();

    assert_eq!(cwd, world.project.to_str().unwrap());
    assert_eq!(
        std::fs::read_to_string(world.project.join("README.md")).unwrap(),
        "safely transferred\n"
    );
    assert_eq!(
        std::fs::read_to_string(source.join("after-crash.txt")).unwrap(),
        "preserve remainder\n"
    );
}
