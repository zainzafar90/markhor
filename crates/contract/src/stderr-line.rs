use std::io;

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};

/* only a line's head is buffered */
pub const MAX_LINE_BYTES: usize = 4096;

/* false at stream end; line overflow dropped unread */
pub async fn read_capped_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    line: &mut Vec<u8>,
) -> io::Result<bool> {
    line.clear();

    let read = (&mut *reader)
        .take(MAX_LINE_BYTES as u64)
        .read_until(b'\n', line)
        .await?;

    if read == 0 {
        return Ok(false);
    }

    if was_cut(line) {
        skip_line(reader).await?;
    }

    Ok(true)
}

pub fn was_cut(line: &[u8]) -> bool {
    line.len() == MAX_LINE_BYTES && line.last() != Some(&b'\n')
}

async fn skip_line<R: AsyncBufRead + Unpin>(reader: &mut R) -> io::Result<()> {
    loop {
        let buffer = reader.fill_buf().await?;

        if buffer.is_empty() {
            return Ok(());
        }

        let newline = buffer.iter().position(|byte| *byte == b'\n');
        let used = newline.map_or(buffer.len(), |index| index + 1);

        reader.consume(used);

        if newline.is_some() {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::BufReader;

    use super::*;

    #[tokio::test]
    async fn a_line_longer_than_the_cap_is_cut_and_the_next_line_stays_whole() {
        let mut bytes = vec![b'a'; 1024 * 1024];

        bytes.extend_from_slice(b"\nnext\n");

        let mut reader = BufReader::new(&bytes[..]);
        let mut line = Vec::new();

        assert!(read_capped_line(&mut reader, &mut line).await.unwrap());
        assert_eq!(line.len(), MAX_LINE_BYTES);
        assert!(read_capped_line(&mut reader, &mut line).await.unwrap());
        assert_eq!(line, b"next\n");
        assert!(!read_capped_line(&mut reader, &mut line).await.unwrap());
    }

    #[tokio::test]
    async fn a_line_of_exactly_the_cap_with_its_newline_is_not_skipped_into() {
        let mut bytes = vec![b'a'; MAX_LINE_BYTES - 1];

        bytes.extend_from_slice(b"\nnext\n");

        let mut reader = BufReader::new(&bytes[..]);
        let mut line = Vec::new();

        assert!(read_capped_line(&mut reader, &mut line).await.unwrap());
        assert_eq!(line.len(), MAX_LINE_BYTES);
        assert!(read_capped_line(&mut reader, &mut line).await.unwrap());
        assert_eq!(line, b"next\n");
    }
}
