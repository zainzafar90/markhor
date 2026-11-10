use std::sync::Arc;

const MASKED: &[u8] = b"***";
/* hold value meaning no more bytes come */
const END: usize = usize::MAX;

/* masks secrets in a stream split anywhere */
#[derive(Clone, Default)]
pub struct SecretMask {
    values: Arc<[Box<[u8]>]>,
    /* shorter unfinished prefixes are sent, rest masked */
    min_hold: usize,
    window: Vec<u8>,
    sent: usize,
}

impl SecretMask {
    pub fn new(values: &[String], min_hold: usize) -> Self {
        Self {
            values: values
                .iter()
                .filter(|value| !value.is_empty())
                .map(|value| value.as_bytes().into())
                .collect(),
            min_hold: min_hold.max(1),
            window: Vec::new(),
            sent: 0,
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

        self.window.extend_from_slice(chunk);
        self.scan(self.min_hold)
    }

    /* the held tail, at the stream's end */
    pub fn finish(&mut self) -> Vec<u8> {
        let out = self.scan(END);

        self.window.clear();
        self.sent = 0;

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
            window: Vec::new(),
            sent: 0,
        }
    }

    /* both secret sets, a new stream */
    pub fn joined(&self, other: &Self) -> Self {
        let mut values = self.values.to_vec();

        for value in other.values.iter() {
            if !values.contains(value) {
                values.push(value.clone());
            }
        }

        Self {
            values: values.into(),
            min_hold: self.min_hold.max(other.min_hold),
            window: Vec::new(),
            sent: 0,
        }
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

    /* cut text: a trailing secret start is masked */
    pub fn clipped(&self, text: &str) -> String {
        if self.is_empty() {
            return text.to_owned();
        }

        let mut fresh = self.fresh();

        fresh.window.extend_from_slice(text.as_bytes());

        let mut out = fresh.scan(1);

        if !fresh.window.is_empty() {
            out.extend_from_slice(MASKED);
        }

        String::from_utf8_lossy(&out).into_owned()
    }

    fn scan(&mut self, min_hold: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.window.len());
        let mut keep = None;
        let mut at = 0;

        while at < self.window.len() {
            let rest = &self.window[at..];

            if let Some(len) = self.full_at(rest) {
                if min_hold != END && self.starts_one(rest) {
                    keep.get_or_insert(at);

                    break;
                }

                if at + len > self.sent {
                    out.extend_from_slice(MASKED);
                }

                at += len;
                keep = None;

                continue;
            }

            if self.starts_one(rest) {
                keep.get_or_insert(at);

                if rest.len() >= min_hold {
                    break;
                }
            }

            if at >= self.sent {
                out.push(rest[0]);
            }

            at += 1;
        }

        let keep = keep.unwrap_or(self.window.len());

        self.sent = self.sent.max(at) - keep;
        self.window.drain(..keep);

        out
    }

    fn full_at(&self, rest: &[u8]) -> Option<usize> {
        self.values
            .iter()
            .filter(|value| rest.starts_with(value))
            .map(|value| value.len())
            .max()
    }

    fn starts_one(&self, rest: &[u8]) -> bool {
        self.values
            .iter()
            .any(|value| value.len() > rest.len() && value.starts_with(rest))
    }
}

impl std::fmt::Debug for SecretMask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretMask")
            .field("values", &self.values.len())
            .finish()
    }
}

#[cfg(test)]
#[path = "secrets-mask-stream-tests.rs"]
mod tests;
