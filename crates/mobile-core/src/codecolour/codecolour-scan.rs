use super::codecolour_kind::CodeKind;
use super::codecolour_lang::Lang;

/* spans in char indices, end exclusive; one forward pass */
pub fn scan(chars: &[char], lang: &Lang) -> Vec<(usize, usize, CodeKind)> {
    let mut spans = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if let Some(end) = comment_end(chars, i, lang) {
            spans.push((i, end, CodeKind::Comment));
            i = end;
        } else if let Some(end) = string_end(chars, i, lang) {
            spans.push((i, end, CodeKind::String));
            i = end;
        } else if is_ident_start(c) {
            let end = take_while(chars, i, is_ident);

            if lang.keywords.contains(&word(chars, i, end).as_str()) {
                spans.push((i, end, CodeKind::Keyword));
            }
            i = end;
        } else if c.is_ascii_digit() {
            let end = take_while(chars, i, is_number);

            spans.push((i, end, CodeKind::Number));
            i = end;
        } else {
            i += 1;
        }
    }

    spans
}

fn starts_with(chars: &[char], at: usize, marker: &str) -> bool {
    marker
        .chars()
        .enumerate()
        .all(|(k, m)| chars.get(at + k) == Some(&m))
}

fn find(chars: &[char], from: usize, marker: &str) -> Option<usize> {
    (from..chars.len()).find(|&k| starts_with(chars, k, marker))
}

fn comment_end(chars: &[char], i: usize, lang: &Lang) -> Option<usize> {
    if lang.line_comments.iter().any(|m| starts_with(chars, i, m)) {
        return Some(line_end(chars, i));
    }

    let (open, close) = lang.block_comment?;

    if !starts_with(chars, i, open) {
        return None;
    }

    let after = i + open.chars().count();

    Some(find(chars, after, close).map_or(chars.len(), |k| k + close.chars().count()))
}

fn line_end(chars: &[char], from: usize) -> usize {
    (from..chars.len())
        .find(|&k| chars[k] == '\n')
        .unwrap_or(chars.len())
}

fn string_end(chars: &[char], i: usize, lang: &Lang) -> Option<usize> {
    let quote = chars[i];

    if !lang.quotes.contains(&quote) {
        return None;
    }

    if lang.triple_quotes.contains(&quote) && chars[i..].starts_with(&[quote; 3]) {
        let triple: String = [quote; 3].iter().collect();

        return Some(find(chars, i + 3, &triple).map_or(chars.len(), |k| k + 3));
    }

    let multiline = lang.multiline_quotes.contains(&quote);
    let mut j = i + 1;

    while j < chars.len() {
        match chars[j] {
            '\\' => j += 2,
            c if c == quote => return Some(j + 1),
            '\n' if !multiline => return Some(j),
            _ => j += 1,
        }
    }

    Some(chars.len())
}

fn take_while(chars: &[char], from: usize, keep: fn(char) -> bool) -> usize {
    (from..chars.len())
        .find(|&k| !keep(chars[k]))
        .unwrap_or(chars.len())
}

fn word(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_number(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '_'
}
