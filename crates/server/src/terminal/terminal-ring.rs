use std::collections::VecDeque;

/* the kept tail of one terminal, addressed by byte offset */
pub struct OutputRing {
    bytes: VecDeque<u8>,
    start: u64,
    cap: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Read {
    Idle,
    Bytes { offset: u64, data: Vec<u8> },
    /* the cursor is older than the kept tail */
    Dropped,
    Ahead,
}

pub struct Snapshot {
    pub end: u64,
    pub dropped: bool,
    pub data: Vec<u8>,
}

impl OutputRing {
    pub fn new(cap: usize) -> Self {
        Self {
            bytes: VecDeque::new(),
            start: 0,
            cap,
        }
    }

    pub fn end(&self) -> u64 {
        self.start + self.bytes.len() as u64
    }

    pub fn kept(&self) -> usize {
        self.bytes.len()
    }

    pub fn push(&mut self, data: &[u8]) {
        self.bytes.extend(data);

        let over = self.bytes.len().saturating_sub(self.cap);

        if over > 0 {
            self.bytes.drain(..over);
            self.start += over as u64;
        }
    }

    pub fn read(&self, from: u64, max: usize) -> Read {
        let end = self.end();

        if from > end {
            return Read::Ahead;
        }

        if from < self.start {
            return Read::Dropped;
        }

        if from == end {
            return Read::Idle;
        }

        let first = (from - self.start) as usize;
        let last = (first + max).min(self.bytes.len());

        Read::Bytes {
            offset: from,
            data: self.bytes.range(first..last).copied().collect(),
        }
    }

    /* never starts inside a UTF-8 character */
    pub fn snapshot(&self) -> Snapshot {
        let dropped = self.start > 0;
        let mut data: Vec<u8> = self.bytes.iter().copied().collect();

        if dropped {
            let skip = data
                .iter()
                .take_while(|byte| (**byte & 0xc0) == 0x80)
                .count();

            data.drain(..skip);
        }

        Snapshot {
            end: self.end(),
            dropped,
            data,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_viewer_at_the_end_has_nothing_to_read() {
        let mut ring = OutputRing::new(8);

        ring.push(b"abc");

        assert_eq!(ring.read(3, 100), Read::Idle);
    }

    #[test]
    fn a_viewer_resumes_from_its_own_offset() {
        let mut ring = OutputRing::new(16);

        ring.push(b"hello world");

        assert_eq!(
            ring.read(6, 100),
            Read::Bytes {
                offset: 6,
                data: b"world".to_vec()
            }
        );
    }

    #[test]
    fn one_read_never_passes_the_chunk_cap() {
        let mut ring = OutputRing::new(16);

        ring.push(b"0123456789");

        assert_eq!(
            ring.read(0, 4),
            Read::Bytes {
                offset: 0,
                data: b"0123".to_vec()
            }
        );
    }

    #[test]
    fn a_viewer_behind_the_kept_output_is_told_it_was_dropped() {
        let mut ring = OutputRing::new(4);

        ring.push(b"abcdefgh");

        assert_eq!(ring.read(2, 100), Read::Dropped);
        assert_eq!(
            ring.read(4, 100),
            Read::Bytes {
                offset: 4,
                data: b"efgh".to_vec()
            }
        );
    }

    #[test]
    fn memory_stays_at_the_cap_however_much_is_written() {
        let mut ring = OutputRing::new(1024);

        for _ in 0..1000 {
            ring.push(&[b'x'; 700]);
        }

        assert_eq!(ring.kept(), 1024);
        assert_eq!(ring.end(), 700_000);
    }

    #[test]
    fn a_cursor_past_the_end_is_not_a_valid_resume_point() {
        let mut ring = OutputRing::new(8);

        ring.push(b"abc");

        assert_eq!(ring.read(4, 100), Read::Ahead);
    }

    #[test]
    fn a_snapshot_after_a_drop_never_starts_inside_a_character() {
        let mut ring = OutputRing::new(4);

        ring.push("aé€".as_bytes());

        let snapshot = ring.snapshot();

        assert!(snapshot.dropped);
        assert!(std::str::from_utf8(&snapshot.data).is_ok());
        assert_eq!(snapshot.end, 6);
    }

    #[test]
    fn a_snapshot_of_everything_kept_is_not_marked_dropped() {
        let mut ring = OutputRing::new(16);

        ring.push(b"abc");

        let snapshot = ring.snapshot();

        assert!(!snapshot.dropped);
        assert_eq!(snapshot.data, b"abc".to_vec());
    }
}
