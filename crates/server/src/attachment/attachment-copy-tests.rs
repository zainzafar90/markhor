use markhor_contract::ids::{AttachmentId, ConversationId};

use crate::attachment::copy::insert_copy;
use crate::attachment::link::link_attachments;
use crate::attachment::row::load;
use crate::attachment::test_kit::{chat, ready_file};
use crate::store::handle::Store;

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
