use super::codecolour_diff::scan_diff;
use super::codecolour_kind::{CodeKind, CodeSpan};
use super::codecolour_lang::{Syntax, lookup};
use super::codecolour_scan::scan;
use crate::diff::diff_lines::MAX_PATCH_LINES;

/* bounds one huge line */
pub const MAX_CODE_CHARS: usize = 200_000;

/* empty means plain */
pub fn colour_spans(text: &str, language: Option<&str>) -> Vec<CodeSpan> {
    let Some(syntax) = language.and_then(lookup) else {
        return Vec::new();
    };

    if text.len() > MAX_CODE_CHARS || text.lines().count() > MAX_PATCH_LINES {
        return Vec::new();
    }

    let chars: Vec<char> = text.chars().collect();
    let found = match syntax {
        Syntax::Code(lang) => scan(&chars, lang),
        Syntax::Diff => scan_diff(&chars),
    };
    let offsets = utf16_offsets(&chars);

    found
        .into_iter()
        .map(|(start, end, kind)| span(&offsets, start, end, kind))
        .collect()
}

fn span(offsets: &[u32], start: usize, end: usize, kind: CodeKind) -> CodeSpan {
    CodeSpan {
        start: offsets[start],
        end: offsets[end.min(offsets.len() - 1)],
        kind,
    }
}

/* UTF-16 index of each char, plus total */
fn utf16_offsets(chars: &[char]) -> Vec<u32> {
    let mut total = 0u32;
    let mut offsets = Vec::with_capacity(chars.len() + 1);

    for c in chars {
        offsets.push(total);
        total += c.len_utf16() as u32;
    }
    offsets.push(total);

    offsets
}

#[uniffi::export]
pub fn colour_code(text: String, language: Option<String>) -> Vec<CodeSpan> {
    colour_spans(&text, language.as_deref())
}
