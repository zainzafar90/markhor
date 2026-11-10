use crate::secrets::mask_stream::SecretMask;

pub const OUTPUT_CAP: usize = 32 * 1024;

/* the newest bytes win; the head is dropped */
#[derive(Debug, Default)]
pub struct OutputTail {
    bytes: Vec<u8>,
    truncated: bool,
    changed: bool,
    mask: SecretMask,
}

impl OutputTail {
    /* masked before keeping, so cuts expose nothing */
    pub fn push(&mut self, chunk: &[u8]) {
        let clean = self.mask.push(chunk);

        self.keep(&clean);
    }

    /* the stream ended: release the held tail */
    pub fn finish(&mut self) {
        let rest = self.mask.finish();

        self.keep(&rest);
    }

    fn keep(&mut self, chunk: &[u8]) {
        if chunk.is_empty() {
            return;
        }

        self.bytes.extend_from_slice(chunk);
        self.changed = true;

        if self.bytes.len() > OUTPUT_CAP {
            let extra = self.bytes.len() - OUTPUT_CAP;

            self.bytes.drain(..extra);
            self.truncated = true;
        }
    }

    pub fn hide(&mut self, values: &[String]) {
        self.mask = SecretMask::new(values, 1);
    }

    pub fn note(&mut self, line: &str) {
        self.push(format!("{line}\n").as_bytes());
    }

    /* true once per change, for throttled saves */
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }

    /* a cut head may split a character */
    pub fn text(&self) -> String {
        let start = match self.truncated {
            true => self
                .bytes
                .iter()
                .position(|byte| (byte & 0b1100_0000) != 0b1000_0000)
                .unwrap_or(0),
            false => 0,
        };

        String::from_utf8_lossy(&self.bytes[start..]).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_output_is_kept_whole_and_marked_changed_once() {
        let mut tail = OutputTail::default();

        tail.push(b"hello ");
        tail.note("world");

        assert_eq!(tail.text(), "hello world\n");
        assert!(!tail.truncated());
        assert!(tail.take_changed());
        assert!(!tail.take_changed());
    }

    #[test]
    fn long_output_keeps_the_tail_because_failures_print_last() {
        let mut tail = OutputTail::default();

        tail.push(&vec![b'a'; OUTPUT_CAP]);
        tail.push(b"the error");

        assert!(tail.truncated());
        assert_eq!(tail.text().len(), OUTPUT_CAP);
        assert!(tail.text().ends_with("the error"));
    }

    #[test]
    fn a_secret_in_two_chunks_or_cut_by_the_cap_never_shows() {
        let secret = "sk-live-0123456789";
        let mut tail = OutputTail::default();

        tail.hide(&[secret.to_owned()]);
        tail.push(b"key sk-live-01");
        assert!(tail.take_changed());
        assert_eq!(tail.text(), "key ");

        tail.push(b"23456789 ok\n");
        tail.push(&vec![b'a'; OUTPUT_CAP - 14]);
        tail.push(b" sk-live");
        assert!(!tail.text().ends_with("sk-live"));
        tail.finish();

        let text = tail.text();

        assert!(tail.truncated());
        assert!(
            text.starts_with("** ok\n") && !text.contains("23456789"),
            "{text}"
        );
        assert!(text.ends_with(" sk-live"), "{text}");
    }

    #[test]
    fn a_cut_through_a_character_drops_its_stray_bytes() {
        let mut tail = OutputTail::default();

        tail.push("é".repeat(OUTPUT_CAP / 2).as_bytes());
        tail.push(b"x");

        assert!(!tail.text().contains('\u{fffd}'));
        assert!(tail.text().ends_with('x'));
    }
}
