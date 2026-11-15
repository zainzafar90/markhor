use markhor_contract::attachment::{AttachmentKind, NewAttachment};
use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::{AttachmentId, CommandId, ConversationId};
use rusqlite::{Connection, params};

use crate::attachment::claim::claim_attachments;
use crate::attachment::link::{link_attachments, linked_claimed_by};
use crate::attachment::row::{claimed_by, delete_unclaimed, insert_new, mark_ready};
use crate::store::handle::Store;

async fn rig() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();

    (dir, store)
}

fn chat(conn: &Connection, id: ConversationId) {
    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness)
         VALUES (?1, 'chat', '/tmp', 'default', ?1, 'now', 'fake')",
        params![id.to_string()],
    )
    .unwrap();
}

fn ready_file(conn: &Connection, owner: ConversationId) -> AttachmentId {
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

    insert_new(conn, owner, &body, None).unwrap();
    conn.execute(
        "UPDATE attachments SET received = size WHERE attachment_id = ?1",
        params![id.to_string()],
    )
    .unwrap();
    mark_ready(conn, id, "image/png").unwrap();

    id
}

fn send(files: &[AttachmentId]) -> SubmitCommand {
    SubmitCommand {
        command_id: CommandId::new_v7(),
        kind: CommandKind::QueueNext,
        text: "go".to_owned(),
        settings: CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: None,
        attachments: files.to_vec(),
        images_as_files: false,
        skip_idle_compaction: false,
        retry_of: None,
    }
}

#[tokio::test]
async fn a_linked_file_claims_into_a_second_chat_without_a_second_upload() {
    let (_dir, store) = rig().await;
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    store
        .write(move |tx| {
            chat(tx, first);
            chat(tx, second);

            let file = ready_file(tx, first);
            let (one, two) = (send(&[file]), send(&[file]));

            link_attachments(tx, &[file], first, second).unwrap();
            claim_attachments(tx, first, &one).unwrap();

            let claimed = claim_attachments(tx, second, &two).unwrap();

            assert_eq!(claimed[0].attachment_id, file);
            assert_eq!(claimed_by(tx, one.command_id).unwrap().len(), 1);
            assert_eq!(linked_claimed_by(tx, two.command_id).unwrap().len(), 1);
            assert!(claimed_by(tx, two.command_id).unwrap().is_empty());

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn a_file_without_a_link_still_belongs_to_the_other_chat() {
    let (_dir, store) = rig().await;
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    store
        .write(move |tx| {
            chat(tx, first);
            chat(tx, second);

            let file = ready_file(tx, first);
            let refused = claim_attachments(tx, second, &send(&[file])).unwrap_err();

            assert!(refused.to_string().contains("belongs to another chat"));

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn a_link_is_claimed_once_so_a_second_send_of_it_is_refused() {
    let (_dir, store) = rig().await;
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    store
        .write(move |tx| {
            chat(tx, first);
            chat(tx, second);

            let file = ready_file(tx, first);

            link_attachments(tx, &[file], first, second).unwrap();
            claim_attachments(tx, second, &send(&[file])).unwrap();

            let refused = claim_attachments(tx, second, &send(&[file])).unwrap_err();

            assert!(refused.to_string().contains("already sent"));

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn linking_a_file_from_the_wrong_chat_is_refused() {
    let (_dir, store) = rig().await;
    let (first, second, third) = (
        ConversationId::new_v7(),
        ConversationId::new_v7(),
        ConversationId::new_v7(),
    );

    store
        .write(move |tx| {
            chat(tx, first);
            chat(tx, second);
            chat(tx, third);

            let file = ready_file(tx, first);
            let refused = link_attachments(tx, &[file], second, third).unwrap_err();

            assert!(refused.to_string().contains("belongs to another chat"));

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn a_file_a_linked_chat_already_sent_is_never_deleted_with_the_owner_unsent() {
    let (_dir, store) = rig().await;
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    store
        .write(move |tx| {
            chat(tx, first);
            chat(tx, second);

            let file = ready_file(tx, first);

            link_attachments(tx, &[file], first, second).unwrap();
            claim_attachments(tx, second, &send(&[file])).unwrap();

            assert!(!delete_unclaimed(tx, file).unwrap());

            let stored: i64 = tx
                .query_row("SELECT COUNT(*) FROM attachments", [], |row| row.get(0))
                .unwrap();

            assert_eq!(stored, 1);

            Ok(())
        })
        .await
        .unwrap();
}
