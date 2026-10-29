use crate::rich::rich_mend_inline::close_inline;

/* ported from apps/web markdown-mend.ts */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaf {
    Code,
    Paragraph,
    Heading,
    Other,
}

/* breaks the setext reading without showing anything */
const ZERO_WIDTH_SPACE: char = '\u{200b}';

fn indent_stripped(line: &str) -> &str {
    let spaces = line.chars().take_while(|ch| *ch == ' ').count().min(3);

    &line[spaces..]
}

fn last_line(source: &str) -> (Option<usize>, &str) {
    match source.rfind('\n') {
        Some(at) => (Some(at), &source[at + 1..]),
        None => (None, source),
    }
}

fn uniform(text: &str, set: &[char]) -> Option<(char, usize)> {
    let first = text.chars().next().filter(|ch| set.contains(ch))?;

    text.chars()
        .all(|ch| ch == first)
        .then(|| (first, text.chars().count()))
}

/* list and quote markers in front of a line, as the web strips them */
fn without_container(line: &str) -> &str {
    let mut rest = indent_stripped(line);

    loop {
        if let Some(after) = rest.strip_prefix('>') {
            rest = indent_stripped(after.strip_prefix(' ').unwrap_or(after));
            continue;
        }

        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let marker = if digits > 0 { digits + 1 } else { 1 };
        let bullet = digits == 0 && rest.starts_with(['-', '*', '+']);
        let ordered = digits > 0 && rest[digits..].starts_with(['.', ')']);

        if (bullet || ordered) && rest[marker..].starts_with(' ') {
            rest = indent_stripped(&rest[marker + 1..]);
            continue;
        }

        return rest;
    }
}

/* a half-typed closing fence never shows as code */
fn mend_fence(source: &str) -> Option<String> {
    let first = without_container(source.lines().next()?);
    let mark = first.chars().next().filter(|ch| matches!(ch, '`' | '~'))?;
    let open = first.chars().take_while(|ch| *ch == mark).count();
    let (newline, last) = last_line(source);
    let (_, size) = uniform(without_container(last), &[mark])?;

    (open >= 3 && size < open).then(|| source[..newline.unwrap_or(0)].to_owned())
}

/* one or two backticks may be opening a fence */
fn mend_fence_start(source: &str) -> Option<String> {
    let (newline, last) = last_line(source);
    let marks = uniform(without_container(last), &['`', '~'])?;

    (marks.1 <= 2).then(|| source[..newline.unwrap_or(0)].to_owned())
}

fn cell_count(row: &str) -> usize {
    let row = row.trim();
    let row = row.strip_prefix('|').unwrap_or(row);
    let row = row.strip_suffix('|').unwrap_or(row);

    row.split('|').count()
}

fn delimiter_partial(line: &str) -> bool {
    let rest = indent_stripped(line);

    rest.strip_prefix('|').is_some_and(|tail| {
        tail.chars()
            .all(|ch| matches!(ch, '|' | ':' | '-' | ' ' | '\t'))
    })
}

/* a partial delimiter row shows the table early */
fn mend_table(source: &str) -> Option<String> {
    let lines: Vec<&str> = source.split('\n').collect();
    let partial = lines.last().copied()?;
    let head = lines.len().checked_sub(2).and_then(|at| lines.get(at))?;

    if !head.contains('|') || !delimiter_partial(partial) {
        return None;
    }

    let indent = &partial[..partial.find('|').unwrap_or(0)];
    let row = format!("{indent}{}|", "| --- ".repeat(cell_count(head)));
    let mut kept: Vec<&str> = lines[..lines.len() - 1].to_vec();

    kept.push(&row);

    Some(kept.join("\n"))
}

fn setext_partial(line: &str) -> bool {
    let rest = indent_stripped(line);

    matches!(rest, "-" | "--" | "=" | "==")
}

/* "text\n-" usually starts a list, not a heading */
fn setext_at(source: &str) -> Option<usize> {
    let newline = source.rfind('\n')?;
    let above = source[..newline].rsplit('\n').next().unwrap_or_default();

    (!above.trim().is_empty() && setext_partial(&source[newline + 1..])).then_some(newline)
}

fn mend_text(source: &str, setext: bool) -> Option<String> {
    let Some(newline) = setext.then(|| setext_at(source)).flatten() else {
        return close_inline(source);
    };
    let above = &source[..newline];
    let closed = close_inline(above).unwrap_or_else(|| above.to_owned());

    Some(format!("{closed}{}{ZERO_WIDTH_SPACE}", &source[newline..]))
}

/* last leaf's source; None when nothing hangs */
pub fn mend_tail(source: &str, kind: Leaf) -> Option<String> {
    match kind {
        Leaf::Code => mend_fence(source),
        Leaf::Paragraph => mend_fence_start(source)
            .or_else(|| mend_table(source))
            .or_else(|| mend_text(source, false)),
        Leaf::Heading => mend_text(source, true),
        Leaf::Other => None,
    }
}

#[cfg(test)]
#[path = "rich-mend-tests.rs"]
mod tests;
