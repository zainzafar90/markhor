use crate::rich::rich_mend::mend_tail;
use crate::rich::rich_model::RichBlock;
use crate::rich::rich_parse::{Parsed, parse};

const GUARD_BYTES: usize = 64;

/* a blank line after the leaf finishes it */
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

/* from the last top-level block; mended while streaming */
fn tail_of(source: &str, parsed: &Parsed, streaming: bool) -> (usize, Vec<RichBlock>) {
    let Some(&(_, keep)) = parsed.tops.last() else {
        return (0, parsed.blocks.clone());
    };

    let mended = if streaming {
        mended(source, parsed)
    } else {
        None
    };

    (
        keep,
        mended.unwrap_or_else(|| parsed.blocks[keep..].to_vec()),
    )
}

/* definitions in quotes and lists are global */
fn without_containers(mut line: &str) -> &str {
    loop {
        line = line.trim_start();

        let marker = line.strip_prefix(['>', '-', '*', '+']).or_else(|| {
            let digits = line.trim_start_matches(|c: char| c.is_ascii_digit());

            digits
                .strip_prefix(['.', ')'])
                .filter(|_| digits.len() < line.len())
        });

        match marker {
            Some(rest) => line = rest,
            None => return line,
        }
    }
}

/* definitions can follow the text that uses them */
fn has_definition(text: &str) -> bool {
    text.lines().any(|line| {
        let line = without_containers(line);

        line.starts_with('[') && line.contains("]:")
    })
}

pub fn render(source: &str, streaming: bool) -> Vec<RichBlock> {
    let parsed = parse(source);
    let (keep, tail) = tail_of(source, &parsed, streaming);
    let mut blocks = parsed.blocks;

    blocks.truncate(keep);
    blocks.extend(tail);

    blocks
}

/* settled blocks stay in the caller's body; only the last reparses */
#[derive(Default)]
pub struct RichStream {
    settled: usize,
    from: usize,
    guard: String,
    /* a definition anywhere can change every block */
    defined: bool,
    #[cfg(test)]
    shown: Vec<RichBlock>,
}

/* starts on a char boundary */
fn guard_of(head: &str) -> &str {
    let mut start = head.len().saturating_sub(GUARD_BYTES);

    while !head.is_char_boundary(start) {
        start += 1;
    }

    &head[start..]
}

impl RichStream {
    fn follows(&self, text: &str) -> bool {
        text.get(..self.from)
            .is_some_and(|head| guard_of(head) == self.guard)
    }

    /* held: the blocks the last call returned, settled ones first */
    pub fn render_onto(
        &mut self,
        text: &str,
        streaming: bool,
        mut held: Vec<RichBlock>,
    ) -> Vec<RichBlock> {
        if !self.follows(text) || held.len() < self.settled {
            *self = Self::default();
        }

        if self.defined || has_definition(&text[self.from..]) {
            *self = Self {
                defined: true,
                ..Self::default()
            };

            return render(text, streaming);
        }

        let rest = &text[self.from..];
        let mut parsed = parse(rest);
        let (keep, tail) = tail_of(rest, &parsed, streaming);
        /* tables can gain rows from the next block */
        let open_table = matches!(
            parsed.blocks.get(keep.wrapping_sub(1)),
            Some(RichBlock::Table { .. })
        );

        held.truncate(self.settled);

        if streaming && keep > 0 && !open_table {
            let start = parsed.tops.last().map_or(0, |top| top.0);

            held.extend(parsed.blocks.drain(..keep));
            self.settled += keep;
            self.from += start;
            self.guard = guard_of(&text[..self.from]).to_owned();
        } else {
            held.extend(parsed.blocks.into_iter().take(keep));
        }

        held.extend(tail);

        held
    }

    #[cfg(test)]
    pub fn render(&mut self, text: &str, streaming: bool) -> Vec<RichBlock> {
        let held = std::mem::take(&mut self.shown);
        let blocks = self.render_onto(text, streaming, held);

        self.shown.clone_from(&blocks);

        blocks
    }
}

#[cfg(test)]
#[path = "rich-stream-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "rich-stream-define-tests.rs"]
mod define_tests;
