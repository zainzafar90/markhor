use std::path::Path;

const BOM: char = '\u{feff}';
const TITLE_SCAN_BYTES: usize = 64 * 1024;
const MAX_TITLE_CHARS: usize = 120;

pub fn has_page_name(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm"))
}

fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

/* whitespace and whole comments only */
fn skip_preamble(mut text: &str) -> Option<&str> {
    loop {
        text = text.trim_start_matches(|c: char| c.is_ascii_whitespace());

        let Some(after) = text.strip_prefix("<!--") else {
            return Some(text);
        };
        let end = after.find("-->")?;

        text = &after[end + 3..];
    }
}

fn opens_markup(text: &str) -> bool {
    if starts_with_ignore_case(text, "<!doctype html") {
        return true;
    }

    let mut chars = text.chars();

    chars.next() == Some('<') && chars.next().is_some_and(|c| c.is_ascii_alphabetic())
}

/* None: not a page by its bytes */
pub fn page_text(bytes: &[u8]) -> Option<&str> {
    if bytes.contains(&0) {
        return None;
    }

    let text = std::str::from_utf8(bytes).ok()?;
    let body = text.strip_prefix(BOM).unwrap_or(text);

    opens_markup(skip_preamble(body)?).then_some(text)
}

fn scan_window(text: &str) -> &str {
    let mut end = text.len().min(TITLE_SCAN_BYTES);

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    &text[..end]
}

fn find_ignore_case(text: &str, needle: &str) -> Option<usize> {
    text.to_ascii_lowercase().find(needle)
}

/* <title> or <title lang=..>, never <titles> */
fn title_open(window: &str) -> Option<usize> {
    let lower = window.to_ascii_lowercase();
    let mut from = 0;

    loop {
        let found = from + lower[from..].find("<title")?;
        let next = lower[found + 6..].chars().next();

        if next.is_some_and(|c| c == '>' || c == '/' || c.is_ascii_whitespace()) {
            return Some(found);
        }

        from = found + 6;
    }
}

fn decoded(raw: &str) -> String {
    raw.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn tidy(raw: &str) -> String {
    decoded(raw)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/* first <title> in the first 64 KiB */
pub fn page_title(text: &str) -> Option<String> {
    let window = scan_window(text);
    let open = title_open(window)?;
    let rest = &window[open..];
    let start = rest.find('>')? + 1;
    let inner = &rest[start..];
    let end = find_ignore_case(inner, "</title")?;
    let title: String = tidy(&inner[..end])
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_TITLE_CHARS)
        .collect();

    (!title.is_empty()).then_some(title)
}

#[cfg(test)]
#[path = "page-check-tests.rs"]
mod tests;
