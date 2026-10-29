use crate::rich::rich_mend::mend_tail;
use crate::rich::rich_model::RichBlock;
use crate::rich::rich_parse::{Parsed, parse};

const GUARD_BYTES: usize = 64;

/* a blank line after the leaf means it is finished */
fn finished(rest: &str) -> bool {
    let lines: Vec<&str> = rest.split('\n').collect();

    lines.len() >= 3
        && lines[1..lines.len() - 1]
            .iter()
            .any(|line| line.chars().all(|ch| ch == ' ' || ch == '\t'))
}

/* the tail block with its hanging marks closed */
fn mended(source: &str, parsed: &Parsed) -> Option<Vec<RichBlock>> {
    let leaf = parsed.leaf.as_ref()?;
    let top = parsed.tops.last()?.0;
    let end = leaf.end.min(source.len());

    if leaf.kind != crate::rich::rich_mend::Leaf::Code && finished(&source[end..]) {
        return None;
    }

    let fixed = mend_tail(&source[leaf.start..], leaf.kind)?;
    let text = format!("{}{fixed}", &source[top..leaf.start]);

    Some(parse(&text).blocks)
}

/* blocks of a finished or streaming text, mended while streaming */
pub fn render(source: &str, streaming: bool) -> Vec<RichBlock> {
    let parsed = parse(source);

    if !streaming {
        return parsed.blocks;
    }

    let Some(&(_, keep)) = parsed.tops.last() else {
        return parsed.blocks;
    };
    let Some(tail) = mended(source, &parsed) else {
        return parsed.blocks;
    };
    let mut blocks = parsed.blocks;

    blocks.truncate(keep);
    blocks.extend(tail);

    blocks
}

/* settled blocks are kept; only the last top-level block reparses */
#[derive(Default)]
pub struct RichStream {
    settled: Vec<RichBlock>,
    from: usize,
    guard: String,
}

impl RichStream {
    fn follows(&self, text: &str) -> bool {
        let Some(head) = text.get(..self.from) else {
            return false;
        };
        let start = head.len().saturating_sub(GUARD_BYTES);

        head.get(start..).is_some_and(|tail| tail == self.guard)
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn render(&mut self, text: &str, streaming: bool) -> Vec<RichBlock> {
        if !self.follows(text) {
            self.reset();
        }

        let rest = &text[self.from..];
        let parsed = parse(rest);

        /* a table can still gain rows from the block after it */
        let open_table = |keep: usize| {
            matches!(
                parsed.blocks.get(keep.wrapping_sub(1)),
                Some(RichBlock::Table { .. })
            )
        };

        if streaming
            && let Some(&(start, keep)) = parsed.tops.last()
            && keep > 0
            && !open_table(keep)
        {
            self.settled
                .extend(parsed.blocks.iter().take(keep).cloned());
            self.from += start;

            let head = &text[..self.from];
            let at = head.len().saturating_sub(GUARD_BYTES);

            self.guard = head.get(at..).unwrap_or_default().to_owned();
        }

        let tail = render(&text[self.from..], streaming);
        let mut blocks = self.settled.clone();

        blocks.extend(tail);

        blocks
    }
}

#[cfg(test)]
#[path = "rich-stream-tests.rs"]
mod tests;
