use markhor_contract::ids::RunId;

use crate::checkpoint::restore_rows::{TurnRange, load_range};
use crate::checkpoint::store_lock_tests::{add_chat, fixture};

const BAD: &[u8] = b"bad-\xff.txt";
const SHOWN: &str = "bad-\u{fffd}.txt";
const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/* one saved turn that changed one file */
async fn range_with(stored: Option<&'static [u8]>) -> TurnRange {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, _, project) = fixture(dir.path()).await;
    let cwd = dir.path().join("repo");
    let chat = add_chat(&checkpoints.inner.store, project, &cwd).await;
    let run = RunId::new_v7();
    let cwd = cwd.to_str().unwrap().to_owned();

    checkpoints
        .inner
        .store
        .write(move |conn| {
            for kind in ["start", "end"] {
                conn.execute(
                    "INSERT INTO checkpoints
                        (conversation_id, run_id, kind, status, tree_id, files, captured_at, scope_cwd)
                     VALUES (?1, ?2, ?3, 'ready', ?4, ?5, 'now', ?6)",
                    rusqlite::params![
                        chat.to_string(),
                        run.to_string(),
                        kind,
                        TREE,
                        i64::from(kind == "end"),
                        cwd
                    ],
                )?;
            }

            conn.execute(
                "INSERT INTO checkpoint_files (run_id, conversation_id, path, kind, path_bytes)
                 VALUES (?1, ?2, ?3, 'modified', ?4)",
                rusqlite::params![run.to_string(), chat.to_string(), SHOWN, stored],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    checkpoints
        .inner
        .store
        .read(move |conn| load_range(conn, chat, run))
        .await
        .unwrap()
}

#[tokio::test]
async fn a_saved_non_utf_8_name_comes_back_from_the_database_as_its_exact_bytes() {
    let range = range_with(Some(BAD)).await;

    assert_eq!(range.paths, [SHOWN]);
    assert_eq!(range.names.bytes(SHOWN), BAD);
    assert!(range.names.restorable(SHOWN));
}

#[tokio::test]
async fn a_row_saved_before_name_bytes_existed_stays_refused() {
    let range = range_with(None).await;

    assert!(!range.names.restorable(SHOWN));
}
