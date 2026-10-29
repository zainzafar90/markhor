use std::io::{self, Write};

use serde::Serialize;

const CACHE_BYTES: usize = 16 * 1024 * 1024;

struct Budget(usize);

impl Write for Budget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.0 {
            return Err(io::Error::other("pr cache byte budget exceeded"));
        }

        self.0 -= bytes.len();

        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn fits(value: &impl Serialize, slots: usize) -> bool {
    let mut budget = Budget(CACHE_BYTES / slots.max(1));

    serde_json::to_writer(&mut budget, value).is_ok()
}
