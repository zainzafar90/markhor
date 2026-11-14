#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use kit::{open, pair, start};

const CHUNK: usize = 4 * 1024 * 1024;

fn payload(len: usize) -> Vec<u8> {
    (0..len).map(|index| (index % 251) as u8).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_over_two_chunks_uploads_in_pieces_and_comes_back_intact() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let id = owner.chat("attach").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let chat = open(&client, &id).await;
    let bytes = payload(2 * CHUNK + 1234);
    let source = cache.path().join("big.bin");

    std::fs::write(&source, &bytes).unwrap();

    let from_file = chat
        .upload_attachment_file(
            source.to_str().unwrap().into(),
            "big.bin".into(),
            "application/octet-stream".into(),
            None,
            None,
        )
        .await
        .unwrap();
    let from_bytes = chat
        .upload_attachment_bytes(
            bytes.clone(),
            "mem.bin".into(),
            "application/octet-stream".into(),
            None,
            None,
        )
        .await
        .unwrap();

    for (attachment, label) in [(from_file, "file"), (from_bytes, "bytes")] {
        let dest = cache.path().join(format!("{label}.out"));

        chat.attachment_to_file(attachment, dest.to_str().unwrap().into())
            .await
            .unwrap();

        assert!(std::fs::read(&dest).unwrap() == bytes, "{label} round trip");
    }
}

const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52, 0, 0, 0,
    1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0d, 0x49, 0x44, 0x41, 0x54,
    0x78, 0x9c, 0x63, 0xf8, 0xff, 0xff, 0x3f, 0, 5, 0xfe, 2, 0xfe, 0xa7, 0x35, 0x81, 0x84, 0, 0, 0,
    0, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_upload_with_a_thumbnail_serves_it_back() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let id = owner.chat("thumb").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let chat = open(&client, &id).await;
    let image = chat
        .upload_attachment_bytes(
            PNG.to_vec(),
            "p.png".into(),
            "image/png".into(),
            Some(PNG.to_vec()),
            None,
        )
        .await
        .unwrap();

    assert_eq!(chat.attachment_bytes(image, true).await.unwrap(), PNG);
}
