use markhor_contract::attachment::{AttachmentKind, NewAttachment};
use markhor_contract::ids::{AttachmentId, ConversationId};
use rusqlite::params;
use tokio::sync::watch;

use super::*;
use crate::attachment::files::AttachmentDir;
use crate::attachment::row::{insert_new, load};
use crate::store::handle::Store;

const LONG_AGO: &str = "2000-01-01T00:00:00.000Z";

async fn rig() -> (tempfile::TempDir, Uploads, ConversationId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let owner = ConversationId::new_v7();
    let uploads = Uploads::new(store, AttachmentDir::open(dir.path()).unwrap());

    uploads
        .store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness)
                 VALUES (?1, 'chat', '/tmp', 'default', ?1, 'now', 'fake')",
                params![owner.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    (dir, uploads, owner)
}

async fn stale_upload(uploads: &Uploads, owner: ConversationId) -> AttachmentId {
    let id = AttachmentId::new_v7();
    let body = NewAttachment {
        attachment_id: id,
        name: "shot.png".to_owned(),
        mime: "image/png".to_owned(),
        kind: AttachmentKind::Image,
        size: 4,
        width: None,
        height: None,
        thumbnail: None,
    };

    uploads
        .store
        .write(move |tx| {
            insert_new(tx, owner, &body, None)?;
            set_updated_at(tx, id, LONG_AGO);

            Ok(())
        })
        .await
        .unwrap();

    id
}

fn set_updated_at(conn: &rusqlite::Connection, id: AttachmentId, at: &str) {
    conn.execute(
        "UPDATE attachments SET updated_at = ?2 WHERE attachment_id = ?1",
        params![id.to_string(), at],
    )
    .unwrap();
}

async fn exists(uploads: &Uploads, id: AttachmentId) -> bool {
    uploads
        .store
        .read(move |conn| load(conn, id))
        .await
        .unwrap()
        .is_some()
}

#[tokio::test]
async fn an_upload_resumed_after_the_list_was_taken_is_kept() {
    let (_dir, uploads, owner) = rig().await;
    let id = stale_upload(&uploads, owner).await;
    let listed = uploads.store.read(|conn| expired(conn)).await.unwrap();

    assert_eq!(listed, [id]);

    uploads
        .store
        .write(move |tx| {
            set_updated_at(tx, id, "2999-01-01T00:00:00.000Z");

            Ok(())
        })
        .await
        .unwrap();

    assert!(!discard_expired(&uploads, id).await.unwrap());
    assert!(exists(&uploads, id).await);
}

#[tokio::test]
async fn one_pass_takes_a_bounded_batch_and_the_sweep_finishes_the_rest() {
    let (_dir, uploads, owner) = rig().await;

    for _ in 0..BATCH + 5 {
        stale_upload(&uploads, owner).await;
    }

    let listed = uploads.store.read(|conn| expired(conn)).await.unwrap();
    let (_stop, shutdown) = watch::channel(false);

    assert_eq!(listed.len(), BATCH);
    assert_eq!(sweep_once(&uploads, &shutdown).await.unwrap(), BATCH + 5);
    assert!(
        uploads
            .store
            .read(|conn| expired(conn))
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn a_stopped_sweep_leaves_the_next_batch_for_later() {
    let (_dir, uploads, owner) = rig().await;

    for _ in 0..BATCH + 5 {
        stale_upload(&uploads, owner).await;
    }

    let (_stop, shutdown) = watch::channel(true);

    assert_eq!(sweep_once(&uploads, &shutdown).await.unwrap(), BATCH);
}

#[tokio::test]
async fn a_stale_unclaimed_copy_from_an_unsure_rewind_is_swept() {
    let (_dir, uploads, owner) = rig().await;
    let copy = AttachmentId::new_v7();
    let file = uploads
        .store
        .write(move |tx| {
            let file = crate::attachment::test_kit::ready_file(tx, owner);

            crate::attachment::copy::insert_copy(tx, file, copy, Some(owner))?;
            set_updated_at(tx, copy, LONG_AGO);

            Ok(file)
        })
        .await
        .unwrap();
    let (_stop, shutdown) = watch::channel(false);

    assert_eq!(sweep_once(&uploads, &shutdown).await.unwrap(), 1);
    assert!(!exists(&uploads, copy).await);
    assert!(exists(&uploads, file).await);
}
