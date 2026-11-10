use std::ops::Range;

use crate::chat::chat_suggest_code::in_code;
use crate::ffi::ffi_records_suggest::MentionChip;

const MAX_CHIPS: usize = 12;
const TRAILING: &[char] = &['.', ',', ';', ':', ')', '!', '?'];

struct Span {
    path: String,
    range: Range<usize>,
}

fn starts_mention(text: &str, at: usize) -> bool {
    let before = text[..at].chars().next_back();

    before.is_none_or(|c| c.is_whitespace() || "([{>".contains(c))
}

fn span_at(text: &str, at: usize) -> Option<Span> {
    let rest = &text[at + 1..];

    let (path, used) = if let Some(quoted) = rest.strip_prefix('"') {
        let end = quoted.find(['"', '\n'])?;

        if !quoted[end..].starts_with('"') {
            return None;
        }

        (&quoted[..end], end + 2)
    } else {
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '@')
            .unwrap_or(rest.len());
        let path = rest[..end].trim_end_matches(TRAILING);

        (path, path.len())
    };

    /* "@alice" is a person, not a file */
    if path.is_empty() || !path.contains(['/', '.']) {
        return None;
    }

    Some(Span {
        path: path.to_owned(),
        range: at..at + 1 + used,
    })
}

fn spans(text: &str) -> Vec<Span> {
    text.match_indices('@')
        .filter(|(at, _)| starts_mention(text, *at) && !in_code(&text[..*at]))
        .filter_map(|(at, _)| span_at(text, at))
        .collect()
}

pub fn chips(text: &str) -> Vec<MentionChip> {
    let mut seen: Vec<MentionChip> = Vec::new();

    for span in spans(text) {
        if seen.iter().any(|chip| chip.path == span.path) {
            continue;
        }

        let folder = span.path.ends_with('/');
        let trimmed = span.path.trim_end_matches('/');
        let name = trimmed.rsplit('/').next().unwrap_or(trimmed).to_owned();

        seen.push(MentionChip {
            path: span.path,
            name,
            folder,
        });
    }

    seen.truncate(MAX_CHIPS);
    seen
}

/* drops every mention of the path and one following space */
pub fn without(text: &str, path: &str) -> String {
    let mut out = text.to_owned();

    for span in spans(text).into_iter().rev().filter(|s| s.path == path) {
        let end = span.range.end + usize::from(text[span.range.end..].starts_with(' '));

        out.replace_range(span.range.start..end, "");
    }

    out
}

#[cfg(test)]
#[path = "chat-mention-chips-tests.rs"]
mod tests;
