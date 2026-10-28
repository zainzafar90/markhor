use std::io;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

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
        let read = self.reader.read_until(b'\n', &mut self.line).await?;

        if read == 0 && self.line.is_empty() {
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
