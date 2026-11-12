use std::ops::Range;

use crate::find::hidden::marks;
use crate::find::query::MAX_QUERY_CHARS;

/* a link mark: hides_match is always true */
pub const ALWAYS_HIDES: &str = "](";

/* no ASCII query word is longer */
const KEPT_WORD: usize = MAX_QUERY_CHARS;

/* past this, find reads the whole reply */
pub const MAX_MARKS_BYTES: usize = 64 * 1024;

/* hides_match reads this exactly as the reply */
pub fn hidden_marks(text: &str) -> String {
    let Some(marks) = marks() else {
        return ALWAYS_HIDES.to_owned();
    };
    let first_wide = text.bytes().position(|byte| !byte.is_ascii());
    let mut kept = String::new();
    let (mut word, mut kept_word, mut from) = (0..0, None, 0);

    for found in marks.find_iter(text) {
        let mark = &text[found.range()];

        if !mark.starts_with(['`', '~']) || !mark.is_ascii() {
            return ALWAYS_HIDES.to_owned();
        }

        word = last_word(text, from..found.start()).unwrap_or(word);
        kept.push('\n');

        /* a repeated word already ends the marks */
        if kept_word.as_ref() != Some(&word) {
            if first_wide.is_some_and(|at| at < word.end) {
                kept.push('é');
            }

            kept.push_str(&text[word.start.max(word.end.saturating_sub(KEPT_WORD))..word.end]);
            kept_word = Some(word.clone());
        }

        kept.push('\n');
        kept.push_str(mark);
        word = last_word(text, found.range()).unwrap_or(word);
        from = found.end();

        if kept.len() > MAX_MARKS_BYTES {
            return ALWAYS_HIDES.to_owned();
        }
    }

    kept
}

/* None: no letter or digit in range */
fn last_word(text: &str, range: Range<usize>) -> Option<Range<usize>> {
    let part = &text[range.clone()];
    let before = part.trim_end_matches(|c: char| !c.is_alphanumeric());
    let word = before.trim_end_matches(|c: char| c.is_ascii_alphanumeric());

    if before.is_empty() {
        return None;
    }

    Some(range.start + word.len()..range.start + before.len())
}

#[cfg(test)]
#[path = "find-hidden-marks-tests.rs"]
mod tests;
