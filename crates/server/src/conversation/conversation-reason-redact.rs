use zenro_contract::conversation_outcome::REASON_MAX_CHARS;

use crate::git::redact::redact;

const MASK: &str = "[redacted]";
const SECRET_WORDS: [&str; 8] = [
    "password",
    "passwd",
    "pwd",
    "token",
    "secret",
    "key",
    "auth",
    "credential",
];

fn names_secret(key: &str) -> bool {
    let plain: String = key
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();

    SECRET_WORDS.iter().any(|word| plain.contains(word))
}

/* true: the next word is the secret's value */
fn mask_word(word: &str) -> (String, bool) {
    if matches!(word.to_lowercase().as_str(), "bearer" | "basic") {
        return (word.to_owned(), true);
    }

    let Some(at) = word.find(['=', ':']) else {
        return (word.to_owned(), word.starts_with('-') && names_secret(word));
    };
    let (key, value) = word.split_at(at + 1);

    if !names_secret(key) {
        return (word.to_owned(), false);
    }

    if value.is_empty() {
        return (word.to_owned(), true);
    }

    (format!("{key}{MASK}"), false)
}

/* hides password, token and key values */
pub fn mask_secrets(text: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    let mut hide_next = false;

    for word in text.split_whitespace() {
        if hide_next {
            let scheme = matches!(word.to_lowercase().as_str(), "bearer" | "basic");

            words.push(MASK.to_owned());
            hide_next = scheme;
            continue;
        }

        let (shown, hide) = mask_word(word);

        words.push(shown);
        hide_next = hide;
    }

    words.join(" ")
}

/* redact before the cut */
pub fn short_text(text: &str, max_chars: usize) -> String {
    mask_secrets(&redact(text))
        .chars()
        .take(max_chars)
        .collect()
}

pub fn short_reason(text: &str) -> String {
    short_text(text, REASON_MAX_CHARS)
}

#[cfg(test)]
#[path = "conversation-reason-redact-tests.rs"]
mod tests;
