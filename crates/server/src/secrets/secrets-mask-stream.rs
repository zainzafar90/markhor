use std::sync::Arc;

use spans::Live;

/* masks the union of all secret spans, streamed */
#[derive(Clone, Default)]
pub struct SecretMask {
    /* sorted, so a prefix's values are contiguous */
    values: Arc<[Box<[u8]>]>,
    /* shorter unfinished prefixes are sent, rest masked */
    min_hold: usize,
    /* undecided bytes, from absolute offset `sent` */
    window: Vec<u8>,
    sent: usize,
    live: Vec<Live>,
    spans: Vec<(usize, usize)>,
    masked_to: usize,
}

impl SecretMask {
    pub fn new(values: &[String], min_hold: usize) -> Self {
        Self::from_bytes(
            values.iter().map(|value| value.as_bytes().into()).collect(),
            min_hold,
        )
    }

    fn from_bytes(mut values: Vec<Box<[u8]>>, min_hold: usize) -> Self {
        values.retain(|value| !value.is_empty());
        values.sort_unstable();
        values.dedup();

        Self {
            values: values.into(),
            min_hold: min_hold.max(1),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /* bytes safe to send now */
    pub fn push(&mut self, chunk: &[u8]) -> Vec<u8> {
        if self.is_empty() {
            return chunk.to_vec();
        }

        chunk.iter().for_each(|&byte| self.step(byte));
        self.flush(self.held_from().unwrap_or(self.end()).max(self.sent))
    }

    /* the held tail, at the stream's end */
    pub fn finish(&mut self) -> Vec<u8> {
        let out = self.flush(self.end());

        *self = self.fresh();

        out
    }

    pub fn push_text(&mut self, text: &str) -> String {
        String::from_utf8_lossy(&self.push(text.as_bytes())).into_owned()
    }

    pub fn finish_text(&mut self) -> String {
        String::from_utf8_lossy(&self.finish()).into_owned()
    }

    /* same secrets, a new stream */
    pub fn fresh(&self) -> Self {
        Self {
            values: self.values.clone(),
            min_hold: self.min_hold,
            ..Self::default()
        }
    }

    /* both secret sets, a new stream */
    pub fn joined(&self, other: &Self) -> Self {
        let values = self.values.iter().chain(other.values.iter()).cloned();

        Self::from_bytes(values.collect(), self.min_hold.max(other.min_hold))
    }

    /* the secret forms, for deriving more forms */
    pub(crate) fn forms(&self) -> Vec<String> {
        self.values
            .iter()
            .map(|value| String::from_utf8_lossy(value).into_owned())
            .collect()
    }

    /* one complete text, without touching this stream */
    pub fn whole(&self, text: &str) -> String {
        if self.is_empty() {
            return text.to_owned();
        }

        let mut fresh = self.fresh();
        let mut out = fresh.push_text(text);

        out.push_str(&fresh.finish_text());

        out
    }

    fn end(&self) -> usize {
        self.sent + self.window.len()
    }

    /* earliest start long enough to hold back */
    fn held_from(&self) -> Option<usize> {
        let end = self.end();

        self.live
            .iter()
            .filter(|live| end - live.start >= self.min_hold)
            .map(|live| live.start)
            .min()
    }
}

impl std::fmt::Debug for SecretMask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretMask")
            .field("values", &self.values.len())
            .finish()
    }
}

#[path = "secrets-mask-spans.rs"]
mod spans;

#[path = "secrets-mask-cut.rs"]
mod cut;

#[cfg(test)]
#[path = "secrets-mask-stream-tests.rs"]
mod tests;
