use markhor_contract::attachment::{AttachmentKind, NewAttachment};
use markhor_contract::ids::{AttachmentId, ConversationId};
use rusqlite::{Connection, params};

use crate::attachment::copy::insert_copy;
use crate::attachment::link::link_attachments;
use crate::attachment::row::{insert_new, load, mark_ready};
use crate::store::handle::Store;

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

#[tokio::test]
async fn a_copy_belongs_to_the_chat_that_asked_when_it_may_use_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let (owner, linked, stranger) = (
        ConversationId::new_v7(),
        ConversationId::new_v7(),
        ConversationId::new_v7(),
    );

    store
        .write(move |tx| {
            chat(tx, owner);
            chat(tx, linked);
            chat(tx, stranger);

            let file = ready_file(tx, owner);

            link_attachments(tx, &[file], owner, linked).unwrap();

            let (own, via_link, plain, refused) = (
                AttachmentId::new_v7(),
                AttachmentId::new_v7(),
                AttachmentId::new_v7(),
                AttachmentId::new_v7(),
            );

            insert_copy(tx, file, own, Some(owner)).unwrap();
            insert_copy(tx, file, via_link, Some(linked)).unwrap();
            insert_copy(tx, file, plain, None).unwrap();

            assert!(insert_copy(tx, file, refused, Some(stranger)).is_err());
            assert_eq!(load(tx, own).unwrap().unwrap().conversation_id, owner);
            assert_eq!(load(tx, via_link).unwrap().unwrap().conversation_id, linked);
            assert_eq!(load(tx, plain).unwrap().unwrap().conversation_id, owner);

            Ok(())
        })
        .await
        .unwrap();
}
