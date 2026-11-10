use crate::ffi::ffi_records_suggest::{AppliedSuggestion, ComposerTrigger};

/* UTF-16 offset to byte index */
fn byte_at(text: &str, units: u32) -> usize {
    let mut seen = 0u32;

    for (at, c) in text.char_indices() {
        if seen >= units {
            return at;
        }

        seen += u32::try_from(c.len_utf16()).unwrap_or(1);
    }

    text.len()
}

pub fn apply(text: &str, found: &ComposerTrigger, insert: &str) -> AppliedSuggestion {
    let start = byte_at(text, found.start);
    let end = byte_at(text, found.end).max(start);
    let inside = usize::from(insert.starts_with("@\"") && insert.ends_with('"'));
    let units = text[..start].encode_utf16().count() + insert.encode_utf16().count() - inside;
    let caret = u32::try_from(units).unwrap_or(u32::MAX);

    AppliedSuggestion {
        text: format!("{}{insert}{}", &text[..start], &text[end..]),
        caret,
    }
}

#[cfg(test)]
#[path = "chat-suggest-apply-tests.rs"]
mod tests;
