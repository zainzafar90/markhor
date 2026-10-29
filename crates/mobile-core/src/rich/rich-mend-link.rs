use crate::rich::rich_mend_marks::Scan;

/* ported from apps/web markdown-mend-link.ts */
#[derive(Debug, PartialEq, Eq)]
pub enum UrlEnd {
    Closed(usize),
    Typing,
    NotUrl,
}

fn title_closer(ch: char) -> Option<char> {
    match ch {
        '"' | '\'' => Some(ch),
        '(' => Some(')'),
        _ => None,
    }
}

fn skip_space(scan: &mut Scan, text: &[char], from: usize) -> usize {
    let mut at = from;

    while at < text.len() && text[at].is_whitespace() {
        scan.url_budget -= 1;
        at += 1;
    }

    at
}

fn link_close(scan: &mut Scan, text: &[char], from: usize) -> UrlEnd {
    let at = skip_space(scan, text, from);

    match text.get(at) {
        None => UrlEnd::Typing,
        Some(')') => UrlEnd::Closed(at),
        Some(_) => UrlEnd::NotUrl,
    }
}

fn title_end(scan: &mut Scan, text: &[char], from: usize) -> UrlEnd {
    let start = skip_space(scan, text, from);
    let open = text.get(start).copied();

    if start >= text.len() || open == Some(')') {
        return link_close(scan, text, start);
    }

    let (Some(open), Some(closer)) = (open, open.and_then(title_closer)) else {
        return UrlEnd::NotUrl;
    };
    let mut at = start + 1;

    while at < text.len() {
        let ch = text[at];

        scan.url_budget -= 1;

        if ch == closer {
            return link_close(scan, text, at + 1);
        }

        if scan.url_budget < 0 || (open == '(' && ch == '(') {
            return UrlEnd::NotUrl;
        }

        at += if ch == '\\' { 2 } else { 1 };
    }

    UrlEnd::Typing
}

/* budget bounds rescans */
pub fn url_end(scan: &mut Scan, text: &[char], from: usize) -> UrlEnd {
    let mut depth = 0i64;
    let mut at = from;

    while at < text.len() {
        let ch = text[at];

        scan.url_budget -= 1;

        if scan.url_budget < 0 {
            return UrlEnd::NotUrl;
        }

        if ch.is_whitespace() {
            return title_end(scan, text, at);
        }

        if ch == '(' {
            depth += 1;
        } else if ch == ')' && depth == 0 {
            return UrlEnd::Closed(at);
        } else if ch == ')' {
            depth -= 1;
        }

        at += 1;
    }

    UrlEnd::Typing
}
