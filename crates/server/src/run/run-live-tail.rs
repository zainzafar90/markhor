use crate::run::live_text::{END, TAIL_BYTES, capped_lines, fold_progress, masked};

#[derive(Default)]
pub struct Tail {
    /* masked complete lines */
    pub text: String,
    /* unfinished last line, held back */
    pub pending: String,
    pub touched: u64,
}

impl Tail {
    pub fn size(&self) -> usize {
        self.text.len() + self.pending.len()
    }

    /* masked, capped complete lines of this delta */
    pub fn take_lines(&mut self, delta: &str) -> String {
        let mut start = delta.len().saturating_sub(TAIL_BYTES);

        while !delta.is_char_boundary(start) {
            start += 1;
        }

        let joined = if start > 0 {
            self.pending = String::new();
            let cut = &delta[start..];

            cut.find(END).map_or("", |end| &cut[end + 1..]).to_owned()
        } else {
            std::mem::take(&mut self.pending) + delta
        };

        let Some(last) = joined.rfind(END) else {
            self.hold(&joined);
            return String::new();
        };

        self.hold(&joined[last + 1..]);

        let mut folded = String::new();

        fold_progress(&mut folded, &joined[..=last]);

        masked(capped_lines(&folded))
    }

    pub fn hold(&mut self, rest: &str) {
        self.pending = if rest.len() <= TAIL_BYTES {
            rest.to_owned()
        } else {
            String::new()
        };
    }

    pub fn append(&mut self, lines: &str) {
        fold_progress(&mut self.text, lines);

        let drop_to = self.text.len() - capped_lines(&self.text).len();

        self.text.drain(..drop_to);
        self.text.shrink_to(2 * TAIL_BYTES);
    }
}
