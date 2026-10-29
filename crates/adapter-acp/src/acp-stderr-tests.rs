use tokio::io::{AsyncWriteExt, duplex};

use super::*;

#[tokio::test]
async fn a_dropped_turn_drain_releases_stderr_even_when_the_writer_stays_open() {
    let (mut writer, reader) = duplex(64);
    let drain = start_stderr(reader, StderrTail::default());

    writer.write_all(b"initial\n").await.unwrap();
    tokio::task::yield_now().await;
    drop(drain);

    let stopped = tokio::time::timeout(Duration::from_secs(1), async {
        while writer.write_all(b"x\n").await.is_ok() {
            tokio::task::yield_now().await;
        }
    })
    .await;

    assert!(stopped.is_ok(), "the stderr reader detached from its owner");
}
