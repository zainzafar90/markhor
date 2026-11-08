use crate::wire::wire_redact_value::{
    OpenQuote, bare_end, container_end, is_container_start, open_quote, quoted_end, skips,
};

const HIDDEN: &str = "[hidden]";

const SECRET_WORDS: [&str; 12] = [
    "token",
    "secret",
    "password",
    "passwd",
    "pwd",
    "api_key",
    "api-key",
    "apikey",
    "access_key",
    "private_key",
    "credential",
    "cookie",
];

const COUNT_WORDS: [&str; 17] = [
    "count",
    "limit",
    "budget",
    "usage",
    "used",
    "remaining",
    "tokens",
    "token",
    "max",
    "min",
    "input",
    "output",
    "prompt",
    "completion",
    "total",
    "cached",
    "context",
];

fn key_words(key: &str) -> Vec<String> {
    let mut spaced = String::new();
    let mut previous: Option<char> = None;

    for c in key.chars() {
        if c.is_ascii_uppercase()
            && previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit())
        {
            spaced.push('_');
        }

        spaced.push(c);
        previous = Some(c);
    }

    spaced
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn is_token_count(key: &str) -> bool {
    let words = key_words(key);
    let counted = words
        .iter()
        .any(|w| w == "tokens" || w == "usage" || w == "count" || w == "limit");

    counted && words.iter().all(|w| COUNT_WORDS.contains(&w.as_str()))
}

pub(crate) fn is_credential(key: &str) -> bool {
    let lower = key.to_lowercase();
    let named =
        SECRET_WORDS.iter().any(|word| lower.contains(word)) || lower.contains("authorization");

    named && !is_token_count(key)
}

pub fn mask_keyed(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        out.push(c);
        i += 1;

        if c != ':' && c != '=' || !key_before_is_secret(&out[..out.len() - 1]) {
            continue;
        }

        let header = c == ':' && is_header(&out[..out.len() - 1]);

        while i < chars.len() && skips(chars[i], header) {
            out.push(chars[i]);
            i += 1;
        }

        let open = copy_open_quote(&chars, &mut i, &mut out);
        let end = match &open {
            Some(open) => quoted_end(&chars, i, open),
            None if chars.get(i).is_some_and(|c| is_container_start(*c)) => {
                container_end(&chars, i)
            }
            None => bare_end(&chars, i, header && i < chars.len()),
        };

        if end > i {
            out.push_str(HIDDEN);
        }

        i = end;
    }

    out
}

fn copy_open_quote(chars: &[char], at: &mut usize, out: &mut String) -> Option<OpenQuote> {
    let open = open_quote(chars, *at)?;

    out.extend(&chars[*at..*at + open.slashes + 1]);
    *at += open.slashes + 1;

    Some(open)
}

fn is_header(before: &str) -> bool {
    let name = before.trim_end().to_ascii_lowercase();

    ["authorization", "cookie"]
        .iter()
        .any(|each| name.ends_with(each))
}

fn key_before_is_secret(before: &str) -> bool {
    let trimmed = before.trim_end_matches(|c: char| c.is_whitespace() || "\"'\\".contains(c));
    let key: String = trimmed
        .chars()
        .rev()
        .take_while(|c| is_word_char(*c))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    !key.is_empty() && is_credential(&key)
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_-.".contains(c)
}
