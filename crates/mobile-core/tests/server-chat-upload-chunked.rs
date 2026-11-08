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
        )
        .await
        .unwrap();
    let from_bytes = chat
        .upload_attachment_bytes(
            bytes.clone(),
            "mem.bin".into(),
            "application/octet-stream".into(),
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
