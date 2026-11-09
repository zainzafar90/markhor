use std::fs::File;
use std::io::Read;

use axum::body::Bytes;
use futures::Stream;
use tokio::sync::mpsc;

pub const CHUNK_BYTES: usize = 64 * 1024;

pub fn file_chunks(file: File) -> impl Stream<Item = std::io::Result<Bytes>> {
    chunks_upto(file, u64::MAX)
}

/* one chunk in flight; slow client stalls reader */
pub fn chunks_upto(mut file: File, mut left: u64) -> impl Stream<Item = std::io::Result<Bytes>> {
    let (send, receive) = mpsc::channel(1);

    tokio::task::spawn_blocking(move || {
        loop {
            if left == 0 {
                return;
            }

            let mut buffer =
                vec![0u8; CHUNK_BYTES.min(usize::try_from(left).unwrap_or(CHUNK_BYTES))];
            let item = match file.read(&mut buffer) {
                Ok(0) => return,
                Ok(read) => {
                    buffer.truncate(read);
                    left -= read as u64;
                    Ok(Bytes::from(buffer))
                }
                Err(error) => Err(error),
            };
            let failed = item.is_err();

            if send.blocking_send(item).is_err() || failed {
                return;
            }
        }
    });

    futures::stream::unfold(receive, |mut receive| async move {
        receive.recv().await.map(|item| (item, receive))
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use futures::StreamExt;

    use super::*;

    #[tokio::test]
    async fn a_large_file_streams_in_bounded_chunks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big");
        let data = vec![7u8; CHUNK_BYTES * 2 + 5];

        File::create(&path).unwrap().write_all(&data).unwrap();

        let chunks: Vec<_> = file_chunks(File::open(&path).unwrap()).collect().await;

        assert_eq!(chunks.len(), 3);
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.as_ref().unwrap().len() <= CHUNK_BYTES)
        );
        assert_eq!(
            chunks.into_iter().flat_map(|chunk| chunk.unwrap()).count(),
            data.len()
        );
    }
}
