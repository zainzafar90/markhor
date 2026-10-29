use crate::wire::wire_redact_keyed::mask_keyed;

const HIDDEN: &str = "[hidden]";

const URL_TRAILER: &str = ").,;:!]";

/* (prefix, shortest tail) of well-known key shapes */
const PREFIXES: [(&str, usize); 19] = [
    ("sk-", 16),
    ("sk_live_", 16),
    ("sk_test_", 16),
    ("rk_live_", 16),
    ("rk_test_", 16),
    ("ghp_", 20),
    ("gho_", 20),
    ("ghu_", 20),
    ("ghs_", 20),
    ("ghr_", 20),
    ("github_pat_", 20),
    ("glpat-", 20),
    ("xoxb-", 10),
    ("xoxp-", 10),
    ("AIza", 30),
    ("AKIA", 16),
    ("ASIA", 16),
    ("npm_", 30),
    ("eyJ", 6),
];

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_-.".contains(c)
}

/* userinfo, query and fragment can all carry credentials */
fn mask_url_body(address: &str) -> String {
    let trailer_len = address.len() - address.trim_end_matches(|c| URL_TRAILER.contains(c)).len();
    let (body, trailer) = address.split_at(address.len() - trailer_len);
    let path_at = body.find(['/', '?', '#']).unwrap_or(body.len());
    let (authority, path) = body.split_at(path_at);
    let host = match authority.rfind('@') {
        Some(user_end) => format!("{HIDDEN}@{}", &authority[user_end + 1..]),
        None => authority.to_owned(),
    };
    let path = match path.find(['?', '#']) {
        Some(query_at) => format!("{}{HIDDEN}", &path[..=query_at]),
        None => path.to_owned(),
    };

    format!("{host}{path}{trailer}")
}

fn mask_urls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.find("://") {
        let body = at + 3;
        let end = rest[body..]
            .find(|c: char| c.is_whitespace() || "\"'<>`".contains(c))
            .map_or(rest.len(), |index| body + index);

        out.push_str(&rest[..body]);
        out.push_str(&mask_url_body(&rest[body..end]));
        rest = &rest[end..];
    }

    out.push_str(rest);
    out
}

/* a run of token characters after "Bearer " */
fn mask_bearer(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut from = 0;

    while let Some(found) = lower[from..].find("bearer ") {
        let value = from + found + "bearer ".len();
        let run = text[value..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || "._~+/=-".contains(c)))
            .unwrap_or(text.len() - value);

        out.push_str(&text[from..value]);

        if run >= 6 {
            out.push_str(HIDDEN);
        } else {
            out.push_str(&text[value..value + run]);
        }

        from = value + run;
    }

    out.push_str(&text[from..]);
    out
}

fn mask_prefixed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();

    for c in text.chars().chain(std::iter::once('\n')) {
        if is_word_char(c) {
            run.push(c);
            continue;
        }

        let secret = PREFIXES
            .iter()
            .any(|(prefix, tail)| run.starts_with(prefix) && run.len() >= prefix.len() + tail);

        out.push_str(if secret { HIDDEN } else { &run });
        run.clear();
        out.push(c);
    }

    out.pop();
    out
}

/* a display aid, not a security boundary */
pub fn without_secrets(raw: &str) -> String {
    let steps = [mask_urls, mask_bearer, mask_keyed, mask_prefixed];

    steps.iter().fold(raw.to_owned(), |text, step| step(&text))
}

#[cfg(test)]
#[path = "wire-redact-tests.rs"]
mod tests;
