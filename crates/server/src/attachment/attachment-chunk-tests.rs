use std::time::Duration;

use markhor_contract::attachment::{AttachmentKind, NewAttachment};
use markhor_contract::ids::{AttachmentId, ConversationId};
use rusqlite::params;
use tokio::sync::oneshot;

use crate::attachment::budget::UploadBudget;
use crate::attachment::files::AttachmentDir;
use crate::attachment::row::insert_new;
use crate::attachment::upload::Uploads;
use crate::store::handle::Store;

const SHORT: Duration = Duration::from_millis(30);

async fn rig_with_upload() -> (tempfile::TempDir, Uploads, AttachmentId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let owner = ConversationId::new_v7();
    let id = AttachmentId::new_v7();
    let uploads = Uploads::new(store, AttachmentDir::open(dir.path()).unwrap());
    let body = NewAttachment {
        attachment_id: id,
        name: "a.txt".to_owned(),
        mime: "text/plain".to_owned(),
        kind: AttachmentKind::File,
        size: 8,
        width: None,
        height: None,
        thumbnail: None,
    };

    uploads
        .store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness)
                 VALUES (?1, 'chat', '/tmp', 'default', ?1, 'now', 'fake')",
                params![owner.to_string()],
            )?;
            insert_new(tx, owner, &body, None)?;

            Ok(())
        })
        .await
        .unwrap();

    (dir, uploads, id)
}

#[tokio::test]
async fn a_cancelled_request_keeps_its_bytes_reserved_until_the_queued_write_ends() {
    let (_dir, uploads, id) = rig_with_upload().await;
    let budget = UploadBudget::with_limits(100, SHORT);
    let hold = budget.reserve(100).await.unwrap();
    let (locked_tx, locked_rx) = oneshot::channel();
    let (release_tx, release_rx) = oneshot::channel::<()>();
    let dir = uploads.dir.clone();
    let blocker = tokio::spawn(async move {
        dir.serialized(id, async move {
            locked_tx.send(()).unwrap();
            release_rx.await.unwrap();

            Ok(())
        })
        .await
    });

    locked_rx.await.unwrap();

    let request = tokio::spawn({
        let uploads = uploads.clone();

        async move { uploads.put_chunk(id, 0, vec![7; 8], hold).await }
    });

    tokio::time::sleep(SHORT).await;
    request.abort();
    tokio::time::sleep(SHORT).await;

    assert!(
        budget.reserve(1).await.is_err(),
        "the queued chunk still holds its bytes"
    );

    release_tx.send(()).unwrap();
    blocker.await.unwrap().unwrap();

    let mut freed = false;

    for _ in 0..100 {
        if budget.reserve(100).await.is_ok() {
            freed = true;

            break;
        }
    }

    assert!(freed, "the bytes were never returned");
    assert_eq!(uploads.status(id).await.unwrap().received, 8);
}
