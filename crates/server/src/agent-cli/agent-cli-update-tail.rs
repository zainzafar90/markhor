use std::collections::VecDeque;

use zenro_contract::agent_cli::MAX_UPDATE_OUTPUT_BYTES;
use zenro_contract::stderr_redact::redact_line;

/* the last bytes of updater output; redacted only when read */
#[derive(Default)]
pub struct Tail {
    bytes: VecDeque<u8>,
}

impl Tail {
    pub fn push(&mut self, chunk: &[u8]) {
        let chunk = &chunk[chunk.len().saturating_sub(MAX_UPDATE_OUTPUT_BYTES)..];
        let overflow = (self.bytes.len() + chunk.len()).saturating_sub(MAX_UPDATE_OUTPUT_BYTES);

        self.bytes.drain(..overflow);
        self.bytes.extend(chunk);
    }

    /* every line redacted; control characters become spaces */
    pub fn text(&self) -> String {
        let raw: Vec<u8> = self.bytes.iter().copied().collect();
        let text = String::from_utf8_lossy(&raw);

        text.lines()
            .map(|line| redact_line(&plain(line)))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn last_line(&self) -> Option<String> {
        self.text()
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .map(|line| line.trim().chars().take(200).collect())
    }
}

/* carriage returns and escapes would redraw the page's log */
fn plain(line: &str) -> String {
    let line = line.rsplit('\r').next().unwrap_or(line);

    line.chars()
        .map(|c| if c.is_control() && c != '\t' { ' ' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_32_kib_is_kept() {
        let mut tail = Tail::default();

        tail.push(&vec![b'a'; MAX_UPDATE_OUTPUT_BYTES]);
        tail.push(b"\nend");

        let text = tail.text();

        assert!(text.len() <= MAX_UPDATE_OUTPUT_BYTES);
        assert!(text.ends_with("end"));
    }

    #[test]
    fn one_huge_chunk_keeps_its_end() {
        let mut tail = Tail::default();
        let mut chunk = vec![b'x'; MAX_UPDATE_OUTPUT_BYTES * 3];

        chunk.extend_from_slice(b"\nlast words");
        tail.push(&chunk);

        assert!(tail.text().ends_with("last words"));
        assert!(tail.text().len() <= MAX_UPDATE_OUTPUT_BYTES);
    }

    #[test]
    fn a_secret_looking_value_is_redacted_in_the_tail() {
        let mut tail = Tail::default();

        tail.push(b"using token sk-live-0123456789abcdefghij now\n");

        assert!(!tail.text().contains("sk-live"), "{}", tail.text());
    }

    #[test]
    fn a_progress_line_shows_its_final_redraw_only() {
        let mut tail = Tail::default();

        tail.push(b"10%\r50%\r100% done\n");

        assert_eq!(tail.text(), "100% done");
    }

    #[test]
    fn the_last_line_skips_trailing_blank_lines() {
        let mut tail = Tail::default();

        tail.push(b"first\nEACCES: permission denied\n\n\n");

        assert_eq!(
            tail.last_line().as_deref(),
            Some("EACCES: permission denied")
        );
    }
}
