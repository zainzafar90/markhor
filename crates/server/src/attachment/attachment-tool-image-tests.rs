use super::*;
use crate::attachment::test_kit::chat;
use markhor_contract::tool_image::MAX_TOOL_IMAGE_BYTES;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nbody";

fn png_of(len: usize) -> ToolImage {
    let mut data = PNG.to_vec();

    data.resize(len, 0);

    ToolImage {
        media_type: "image/png".to_owned(),
        data,
    }
}

async fn rig() -> (tempfile::TempDir, Store, AttachmentDir, ConversationId) {
    let data = tempfile::tempdir().unwrap();
    let store = Store::open(&data.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let dir = AttachmentDir::open(data.path()).unwrap();
    let owner = ConversationId::new_v7();

    store
        .write(move |tx| {
            chat(tx, owner);

            Ok(())
        })
        .await
        .unwrap();

    (data, store, dir, owner)
}

async fn record_block(store: &Store, owner: ConversationId, block: &'static str) {
    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO blocks (conversation_id, ordinal, block_id, kind, tool_id, name,
                     input_preview)
                 VALUES (?1, 1, ?2, 'tool', 't', 'Read', '')",
                params![owner.to_string(), block],
            )?;

            Ok(())
        })
        .await
        .unwrap();
}

#[test]
fn a_text_file_named_png_is_not_kept() {
    let text = ToolImage {
        media_type: "image/png".to_owned(),
        data: b"not really a picture".to_vec(),
    };

    assert!(acceptable(vec![text]).is_empty());
}

#[test]
fn bytes_decide_the_type_not_the_claim() {
    let jpeg = ToolImage {
        media_type: "image/png".to_owned(),
        data: b"\xff\xd8\xff\xe0jpeg".to_vec(),
    };

    assert_eq!(acceptable(vec![jpeg])[0].0, "image/jpeg");
}

#[test]
fn an_image_over_eight_mib_is_dropped() {
    let kept = acceptable(vec![png_of(MAX_TOOL_IMAGE_BYTES + 1), png_of(64)]);

    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].1.len(), 64);
}

#[test]
fn only_the_first_four_are_kept() {
    assert_eq!(acceptable(vec![png_of(32); 9]).len(), 4);
}

#[test]
fn the_budget_stops_at_the_first_image_that_does_not_fit() {
    let cap = MAX_CHAT_TOOL_IMAGE_BYTES;

    assert_eq!(within_budget(&[10, 10], 0), 2);
    assert_eq!(within_budget(&[10, 10], cap - 10), 1);
    assert_eq!(within_budget(&[10, 10], cap), 0);
}

#[tokio::test]
async fn kept_images_are_stored_referenced_and_claimed() {
    let (_data, store, dir, owner) = rig().await;

    record_block(&store, owner, "tool:b1").await;

    let kept = keep_files(&store, &dir, owner, vec![png_of(32), png_of(16)])
        .await
        .unwrap();

    assert_eq!(kept.len(), 2);
    assert_eq!(dir.read(kept[0].id).unwrap().len(), 32);

    let rows = kept.clone();
    let refs = store
        .write(move |tx| insert_rows(tx, owner, "tool:b1", &rows))
        .await
        .unwrap();

    assert_eq!(refs[0].name, "tool-image-1.png");
    assert_eq!(refs[0].mime, "image/png");
    assert_eq!(refs[1].size, 16);

    let used = store
        .read(move |conn| chat_used(conn, owner))
        .await
        .unwrap();

    assert_eq!(used, 48);
}

#[tokio::test]
async fn images_past_the_chat_cap_are_not_stored() {
    let (_data, store, dir, owner) = rig().await;

    record_block(&store, owner, "tool:b1").await;
    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO attachments (attachment_id, conversation_id, name, mime, kind, size,
                     received, state, command_id, position, created_at, updated_at)
                 VALUES (?1, ?2, 'x.png', 'image/png', 'image', ?3, ?3, 'claimed', 'tool:b1', 0,
                     'now', 'now')",
                params![
                    AttachmentId::new_v7().to_string(),
                    owner.to_string(),
                    i64::try_from(MAX_CHAT_TOOL_IMAGE_BYTES - 40).unwrap()
                ],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let kept = keep_files(&store, &dir, owner, vec![png_of(32), png_of(32)])
        .await
        .unwrap();

    assert_eq!(kept.len(), 1, "the second no longer fits");
}

#[tokio::test]
async fn discarded_files_are_removed() {
    let (_data, store, dir, owner) = rig().await;
    let kept = keep_files(&store, &dir, owner, vec![png_of(32)])
        .await
        .unwrap();

    discard_files(&dir, kept.clone()).await.unwrap();

    assert!(dir.read(kept[0].id).is_err());
}
