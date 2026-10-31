#![allow(clippy::unwrap_used, clippy::expect_used)]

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
