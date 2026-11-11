use super::SecretMask;

const MASKED: &[u8] = b"***";

/* a start whose bytes still prefix some values */
#[derive(Clone, Copy)]
pub(super) struct Live {
    pub(super) start: usize,
    lo: usize,
    hi: usize,
}

impl SecretMask {
    pub(super) fn step(&mut self, byte: u8) {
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
    pub(super) fn flush(&mut self, upto: usize) -> Vec<u8> {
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
