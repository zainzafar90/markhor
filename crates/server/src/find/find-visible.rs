use std::borrow::Cow;
use std::collections::HashSet;

use crate::find::reference::{reference_ids, strip_paragraph};

/* the SQL prefilter uses these too */
pub const HIDING_MARKS: [&str; 4] = ["](", "```", "~~~", "]:"];

#[derive(Clone, Copy)]
pub struct Fence {
    pub mark: char,
    pub len: usize,
}

pub fn visible_text(source: &str) -> Cow<'_, str> {
    if !HIDING_MARKS.iter().any(|mark| source.contains(mark)) {
        return Cow::Borrowed(source);
    }

    let ids = reference_ids(source);
    let mut out = String::with_capacity(source.len());
    let mut open: Option<Fence> = None;
    let mut paragraph: Vec<&str> = Vec::new();

    for line in source.split_inclusive('\n') {
        match open {
            Some(fence) => {
                if closes(line, fence) {
                    open = None;
                }

                out.push_str(line);
            }
            None => match opens(line) {
                Some((fence, end)) => {
                    flush(&mut paragraph, &ids, &mut out);
                    open = Some(fence);
                    out.push_str(&line[..end]);
                    out.push_str(&line[line.trim_end_matches(['\r', '\n']).len()..]);
                }
                None if definition_id(line).is_some() => flush(&mut paragraph, &ids, &mut out),
                None if line.trim().is_empty() => {
                    flush(&mut paragraph, &ids, &mut out);
                    out.push_str(line);
                }
                None => paragraph.push(line),
            },
        }
    }

    flush(&mut paragraph, &ids, &mut out);

    Cow::Owned(out)
}

fn flush(paragraph: &mut Vec<&str>, ids: &HashSet<String>, out: &mut String) {
    for line in strip_paragraph(paragraph, ids) {
        strip_links(&line, out);
    }

    paragraph.clear();
}

fn indented(line: &str) -> &str {
    let rest = line.trim_start_matches(' ');

    if line.len() - rest.len() <= 3 {
        rest
    } else {
        ""
    }
}

fn run_of(text: &str, mark: char) -> usize {
    text.chars().take_while(|&c| c == mark).count()
}

/* backtick info holds no backtick */
pub fn opens(line: &str) -> Option<(Fence, usize)> {
    let rest = indented(line);
    let mark = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = run_of(rest, mark);

    if len < 3 || (mark == '`' && rest[len..].contains('`')) {
        return None;
    }

    Some((Fence { mark, len }, line.len() - rest.len() + len))
}

pub fn closes(line: &str, fence: Fence) -> bool {
    let rest = indented(line);
    let len = run_of(rest, fence.mark);

    len >= fence.len && rest[len..].trim().is_empty()
}

/* [^id]: is a footnote body, shown */
pub fn definition_id(line: &str) -> Option<&str> {
    let rest = indented(line).strip_prefix('[')?;
    let (id, after) = rest.split_once("]:")?;

    (!id.starts_with('^') && !id.contains(']') && !after.trim().is_empty()).then_some(id)
}

fn strip_links(line: &str, out: &mut String) {
    let mut from = 0;
    let mut kept = 0;

    while let Some(found) = line[from..].find("](") {
        let close = from + found;

        match target_end(line, close + 2) {
            Some(end) => {
                let image = image_start(line, kept, close);

                out.push_str(&line[kept..image.unwrap_or(close + 1)]);
                kept = end;
                from = end;
            }
            None => from = close + 2,
        }
    }

    out.push_str(&line[kept..]);
}

fn image_start(line: &str, floor: usize, close: usize) -> Option<usize> {
    let mut depth = 0;

    for (at, c) in line[floor..close].char_indices().rev() {
        let start = floor + at;

        match c {
            ']' => depth += 1,
            '[' if depth > 0 => depth -= 1,
            '[' => return (start > floor && line[..start].ends_with('!')).then(|| start - 1),
            _ => {}
        }
    }

    None
}

fn skip_blanks(line: &str, at: usize) -> usize {
    at + line[at..].len() - line[at..].trim_start_matches([' ', '\t']).len()
}

fn target_end(line: &str, from: usize) -> Option<usize> {
    let mut at = skip_blanks(line, from);

    at = if line[at..].starts_with('<') {
        at + line[at..].find('>')? + 1
    } else {
        bare_target_end(line, at)
    };
    at = skip_blanks(line, at);

    if let Some(closer) = line[at..].chars().next().and_then(title_closer) {
        at += 1 + quoted_len(&line[at + 1..], closer)?;
        at = skip_blanks(line, at);
    }

    line[at..].starts_with(')').then_some(at + 1)
}

fn bare_target_end(line: &str, from: usize) -> usize {
    let mut depth = 0;
    let mut chars = line[from..].char_indices();

    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '(' => depth += 1,
            ')' if depth == 0 => return from + at,
            ')' => depth -= 1,
            c if c.is_whitespace() => return from + at,
            _ => {}
        }
    }

    line.len()
}

fn title_closer(open: char) -> Option<char> {
    match open {
        '"' | '\'' => Some(open),
        '(' => Some(')'),
        _ => None,
    }
}

/* bytes through the closing mark, honoring backslashes */
fn quoted_len(text: &str, closer: char) -> Option<usize> {
    let mut chars = text.char_indices();

    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == closer {
            return Some(at + 1);
        }
    }

    None
}

#[cfg(test)]
#[path = "find-visible-tests.rs"]
mod tests;
