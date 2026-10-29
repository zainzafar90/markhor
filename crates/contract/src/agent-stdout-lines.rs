use std::io;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

/* an agent's stdout lines; a stray non-UTF-8 byte becomes U+FFFD, never an error */
pub struct AgentLines<R> {
    reader: BufReader<R>,
    /* kept across a cancelled read so no partial line is lost */
    line: Vec<u8>,
}

impl<R: AsyncRead + Unpin> AgentLines<R> {
    pub fn new(source: R) -> Self {
        Self {
            reader: BufReader::new(source),
            line: Vec::new(),
        }
    }

    /* None at the end of the stream */
    pub async fn next_line(&mut self) -> io::Result<Option<String>> {
        loop {
            let buffer = self.reader.fill_buf().await?;

            if buffer.is_empty() {
                break;
            }

            let end = buffer.iter().position(|byte| *byte == b'\n');
            let count = end.map_or(buffer.len(), |at| at + 1);

            if count > MAX_LINE_BYTES.saturating_sub(self.line.len()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "agent stdout line exceeds 16 MiB",
                ));
            }

            self.line.extend_from_slice(&buffer[..count]);
            self.reader.consume(count);

            if end.is_some() {
                break;
            }
        }

        if self.line.is_empty() {
            return Ok(None);
        }

        if self.line.last() == Some(&b'\n') {
            self.line.pop();

            if self.line.last() == Some(&b'\r') {
                self.line.pop();
            }
        }

        let text = String::from_utf8_lossy(&self.line).into_owned();

        self.line.clear();

        Ok(Some(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_cancelled_read_keeps_its_partial_line() {
        use tokio::io::AsyncWriteExt;

        let (source, mut writer) = tokio::io::duplex(64);
        let mut lines = AgentLines::new(source);

        writer.write_all(b"first").await.unwrap();

        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(10), lines.next_line())
                .await
                .is_err()
        );

        writer.write_all(b" half\nnext\n").await.unwrap();

        assert_eq!(
            lines.next_line().await.unwrap().as_deref(),
            Some("first half")
        );
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("next"));
    }

    #[tokio::test]
    async fn an_oversized_line_is_rejected_before_reading_the_whole_stream() {
        let bytes = vec![b'x'; 16 * 1024 * 1024 + 1];
        let mut lines = AgentLines::new(bytes.as_slice());

        let error = lines.next_line().await.unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(lines.line.len() <= 16 * 1024 * 1024);
    }

    #[tokio::test]
    async fn a_bad_byte_is_replaced_and_the_next_line_stays_whole() {
        let mut lines = AgentLines::new(&b"bad \xff byte\r\nnext\nlast"[..]);

        assert_eq!(
            lines.next_line().await.unwrap().as_deref(),
            Some("bad \u{fffd} byte")
        );
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("next"));
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("last"));
        assert_eq!(lines.next_line().await.unwrap(), None);
    }
}
