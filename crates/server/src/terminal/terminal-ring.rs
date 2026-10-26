use std::collections::VecDeque;

/* one pty read lands before the oldest bytes are dropped */
const HEADROOM: usize = 64 * 1024;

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
            bytes: VecDeque::with_capacity(cap + HEADROOM),
            start: 0,
            cap,
        }
    }

    pub fn end(&self) -> u64 {
        self.start + self.bytes.len() as u64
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
    pub fn snapshot(&self, newest: usize) -> Snapshot {
        let taken = self.bytes.len().min(newest);
        let skipped = self.bytes.len() - taken;
        let dropped = self.start > 0 || skipped > 0;
        let mut data: Vec<u8> = self.bytes.range(skipped..).copied().collect();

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
#[path = "terminal-ring-tests.rs"]
mod tests;
