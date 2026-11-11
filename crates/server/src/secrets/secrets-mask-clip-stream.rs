use crate::secrets::mask_fields::STREAM_MARKS;
use crate::secrets::mask_stream::SecretMask;

/* a stream cut wherever a whole clip mark lands */
#[derive(Default)]
pub struct ClipStream {
    mask: SecretMask,
    /* an unfinished mark, held until ruled in or out */
    tail: String,
}

impl ClipStream {
    pub fn new(mask: &SecretMask) -> Self {
        Self {
            mask: mask.fresh(),
            tail: String::new(),
        }
    }

    pub fn push(&mut self, text: &str) -> String {
        let mut pending = std::mem::take(&mut self.tail);

        pending.push_str(text);
        self.tail = pending.split_off(pending.len() - open_mark(&pending));
        self.mask.push_cut_text(&pending, &mark_starts(&pending))
    }

    pub fn finish(&mut self) -> String {
        let mut out = self.mask.push_text(&std::mem::take(&mut self.tail));

        out.push_str(&self.mask.finish_text());

        out
    }
}

fn mark_starts(text: &str) -> Vec<usize> {
    let mut starts: Vec<usize> = STREAM_MARKS
        .iter()
        .flat_map(|mark| text.match_indices(mark).map(|(at, _)| at))
        .collect();

    starts.sort_unstable();
    starts
}

/* length of the longest unfinished mark ending text */
fn open_mark(text: &str) -> usize {
    (1..=text.len())
        .rev()
        .find(|&len| {
            text.get(text.len() - len..).is_some_and(|end| {
                STREAM_MARKS
                    .iter()
                    .any(|mark| mark.len() > len && mark.starts_with(end))
            })
        })
        .unwrap_or(0)
}

#[cfg(test)]
#[path = "secrets-mask-clip-stream-tests.rs"]
mod tests;
