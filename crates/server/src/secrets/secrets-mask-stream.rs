use std::sync::Arc;

const MASKED: &[u8] = b"***";

/* a start whose bytes still prefix some values */
#[derive(Clone, Copy)]
struct Live {
    start: usize,
    lo: usize,
    hi: usize,
}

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

    fn step(&mut self, byte: u8) {
        let at = self.end();
        let values = &self.values;
        let spans = &mut self.spans;

        self.window.push(byte);
        self.live.push(Live {
            start: at,
            lo: 0,
            hi: values.len(),
        });
        self.live.retain_mut(|live| {
            let depth = at - live.start;
            let range = &values[live.lo..live.hi];
            let short = |v: &[u8]| v.len() <= depth;

            live.hi = live.lo + range.partition_point(|v| short(v) || v[depth] <= byte);
            live.lo += range.partition_point(|v| short(v) || v[depth] < byte);

            let Some(first) = values.get(live.lo).filter(|_| live.lo < live.hi) else {
                return false;
            };

            if first.len() == depth + 1 {
                spans.push((live.start, at + 1));
            }

            live.hi - live.lo > 1 || first.len() > depth + 1
        });
    }

    /* decides bytes before `upto`: raw, or one mask per merged span */
    fn flush(&mut self, upto: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(upto - self.sent);
        let mut at = self.sent;

        self.spans.sort_unstable();

        let ready = self.spans.partition_point(|&(start, _)| start < upto);

        for (start, end) in self.spans.drain(..ready).collect::<Vec<_>>() {
            let start = start.max(at);

            if end <= start {
                continue;
            }

            self.emit(&mut out, at, start);

            if start >= self.masked_to {
                out.extend_from_slice(MASKED);
            }

            self.masked_to = self.masked_to.max(end);
            at = start;
        }

        self.emit(&mut out, at, upto);
        self.window.drain(..upto - self.sent);
        self.sent = upto;

        out
    }

    fn emit(&self, out: &mut Vec<u8>, from: usize, to: usize) {
        let from = from.max(self.masked_to);

        if from < to {
            out.extend_from_slice(&self.window[from - self.sent..to - self.sent]);
        }
    }
}

impl std::fmt::Debug for SecretMask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretMask")
            .field("values", &self.values.len())
            .finish()
    }
}

#[path = "secrets-mask-cut.rs"]
mod cut;

#[cfg(test)]
#[path = "secrets-mask-stream-tests.rs"]
mod tests;
