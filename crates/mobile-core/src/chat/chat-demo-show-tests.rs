use crate::chat::chat_demo_tests::show_chat;
use crate::ffi::ffi_records_chat::RowBody;

#[tokio::test]
async fn the_show_chat_has_cards_and_a_closing_box() {
    let handle = show_chat().await;
    let rows = handle.rows(handle.row_keys());
    let cards = rows
        .iter()
        .filter(|row| matches!(row.body, RowBody::FileCard { .. }))
        .count();
    let closing = handle
        .composer_state(String::new(), 0)
        .unwrap()
        .closing
        .unwrap();

    assert_eq!(cards, 3);
    assert_eq!(closing.replies.len(), 2);
}

#[tokio::test]
async fn a_reply_sends_once_and_closes_the_box() {
    let handle = show_chat().await;
    let closing = handle
        .composer_state(String::new(), 0)
        .unwrap()
        .closing
        .unwrap();

    handle
        .send_closing_reply(closing.block_id.clone(), 0)
        .await
        .unwrap();

    assert!(
        handle
            .composer_state(String::new(), 0)
            .unwrap()
            .closing
            .is_none()
    );
    assert!(
        handle
            .send_closing_reply(closing.block_id, 1)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_demo_image_reads_and_a_missing_one_is_an_error() {
    let handle = show_chat().await;
    let bytes = handle.project_image_bytes("a.png".into()).await.unwrap();

    assert_eq!(&bytes[1..4], b"PNG");
    assert!(
        handle
            .project_image_bytes("x-gone.png".into())
            .await
            .is_err()
    );
}
