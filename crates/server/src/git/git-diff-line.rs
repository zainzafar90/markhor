use tokio::io::AsyncBufReadExt;

/* the first `keep` bytes of a line, and how many more it had; None at the end */
pub async fn read_capped<R: AsyncBufReadExt + Unpin>(
    reader: &mut R,
    line: &mut Vec<u8>,
    keep: usize,
) -> std::io::Result<Option<u64>> {
    line.clear();

    let mut extra = 0_u64;
    let mut started = false;

    loop {
        let buffered = reader.fill_buf().await?;

        if buffered.is_empty() {
            return Ok(started.then_some(extra));
        }

        started = true;

        let ends = buffered.iter().position(|byte| *byte == b'\n');
        let used = ends.map_or(buffered.len(), |at| at + 1);
        let take = used.min(keep.saturating_sub(line.len()));

        line.extend_from_slice(&buffered[..take]);
        extra += (used - take) as u64;
        reader.consume(used);

        if ends.is_some() {
            return Ok(Some(extra));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::read_capped;

    #[tokio::test]
    async fn a_line_without_a_newline_never_grows_past_the_keep() {
        let input = vec![b'a'; 1000];
        let mut reader = tokio::io::BufReader::with_capacity(16, input.as_slice());
        let mut line = Vec::new();
        let extra = read_capped(&mut reader, &mut line, 100).await.unwrap();

        assert_eq!((line.len(), extra), (100, Some(900)));
        assert_eq!(
            read_capped(&mut reader, &mut line, 100).await.unwrap(),
            None
        );
    }

    #[tokio::test]
    async fn short_lines_come_whole_with_their_newline() {
        let mut reader = tokio::io::BufReader::with_capacity(4, &b"ab\ncdef\ngh"[..]);
        let mut line = Vec::new();
        let mut seen = Vec::new();

        while let Some(extra) = read_capped(&mut reader, &mut line, 100).await.unwrap() {
            assert_eq!(extra, 0);
            seen.push(String::from_utf8(line.clone()).unwrap());
        }

        assert_eq!(seen, ["ab\n", "cdef\n", "gh"]);
    }
}
