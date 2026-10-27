const REDACTED: &str = "[redacted]";
const PREFIXES: [&str; 11] = [
    "sk-",
    "eyJ",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xox",
    "AKIA",
];
const PARAM_NAMES: [&str; 7] = [
    "token",
    "secret",
    "password",
    "passwd",
    "credential",
    "auth",
    "signature",
];
/* markdown and prose that close a link, never part of what is hidden */
const CLOSERS: [char; 8] = [')', ']', '>', '"', '\'', '`', ',', '.'];
const MIN_SECRET: usize = 12;

fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '/' | '=' | '.')
}

/* a credential inside Markdown or punctuation, not only a whole word */
fn hide_prefixed(line: &str) -> (String, u32) {
    let mut out = String::with_capacity(line.len());
    let (mut copied, mut at, mut hidden) = (0, 0, 0);

    while at < line.len() {
        if !line.is_char_boundary(at) {
            at += 1;
            continue;
        }

        let rest = &line[at..];
        let starts = PREFIXES.iter().any(|prefix| rest.starts_with(prefix))
            && !line[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric());

        /* the run is measured only where a prefix starts, so the scan stays linear */
        let run = match starts {
            true => rest.find(|c: char| !token_char(c)).unwrap_or(rest.len()),
            false => 0,
        };

        if run > MIN_SECRET {
            out.push_str(&line[copied..at]);
            out.push_str(REDACTED);
            hidden += 1;
            at += run;
            copied = at;
        } else {
            at += 1;
        }
    }

    out.push_str(&line[copied..]);

    (out, hidden)
}

fn hex(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|digit| digit as u8)
}

/* %74oken is token; a bad escape stays as written */
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;

    while at < bytes.len() {
        let pair = bytes.get(at + 1).zip(bytes.get(at + 2));
        let decoded = match (bytes[at], pair) {
            (b'%', Some((high, low))) => hex(*high).zip(hex(*low)).map(|(h, l)| h * 16 + l),
            _ => None,
        };

        match decoded {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }

    String::from_utf8_lossy(&out).into_owned()
}

fn names_secret(name: &str) -> bool {
    let name = name.to_ascii_lowercase();

    name == "sig" || name.ends_with("key") || PARAM_NAMES.iter().any(|secret| name.contains(secret))
}

/* the whole value goes, whatever it holds; only closing punctuation stays */
fn secret_param(body: &str) -> Option<String> {
    let decoded = percent_decode(body);
    let (name, value) = decoded.split_once('=')?;

    if value.is_empty() || !names_secret(name) {
        return None;
    }

    let trail = &body[body.trim_end_matches(CLOSERS).len()..];

    Some(format!("{name}={REDACTED}{trail}"))
}

/* name=value pieces of one URL's query and fragment */
fn hide_params(url: &str) -> (String, u32) {
    let Some(start) = url.find(['?', '#']) else {
        return (url.to_owned(), 0);
    };
    let (head, params) = url.split_at(start);
    let mut out = head.to_owned();
    let mut hidden = 0;

    for piece in params.split_inclusive(['?', '#', '&']) {
        let (body, mark) = match piece.char_indices().last() {
            Some((at, '?' | '#' | '&')) => (&piece[..at], &piece[at..]),
            _ => (piece, ""),
        };

        match secret_param(body) {
            Some(shown) => {
                out.push_str(&shown);
                out.push_str(mark);
                hidden += 1;
            }
            None => out.push_str(piece),
        }
    }

    (out, hidden)
}

fn hide_url_params(line: &str) -> (String, u32) {
    let mut out = String::with_capacity(line.len());
    let mut hidden = 0;

    for (index, word) in line.split(' ').enumerate() {
        if index > 0 {
            out.push(' ');
        }

        let Some(scheme) = word.find("://") else {
            out.push_str(word);
            continue;
        };
        let (head, url) = word.split_at(scheme);
        let (shown, found) = hide_params(url);

        out.push_str(head);
        out.push_str(&shown);
        hidden += found;
    }

    (out, hidden)
}

pub fn hide_embedded(line: &str) -> (String, u32) {
    let (line, prefixed) = hide_prefixed(line);
    let (line, params) = hide_url_params(&line);

    (line, prefixed + params)
}

#[cfg(test)]
#[path = "share-redact-embedded-tests.rs"]
mod tests;
