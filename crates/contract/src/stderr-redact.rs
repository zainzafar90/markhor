const REDACTED: &str = "[redacted]";
const SECRET_NAMES: [&str; 6] = [
    "token",
    "key",
    "secret",
    "password",
    "bearer",
    "authorization",
];

/* every redactor reads this one list */
pub const CREDENTIAL_PREFIXES: [&str; 12] = [
    "markhor_",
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

#[derive(Clone, Copy)]
pub enum Slot {
    AnyName,
    /* only "name:", "name=" and bearer open one */
    Marked,
}

/* hides anything that looks like a credential */
pub fn redact_line(line: &str) -> String {
    redact_counted(line, Slot::AnyName).0
}

pub fn redact_counted(line: &str, slot: Slot) -> (String, u32) {
    let mut redact_next = false;
    let mut hidden = 0;
    let mut out = String::with_capacity(line.len());

    for (index, word) in line.split(' ').enumerate() {
        if index > 0 {
            out.push(' ');
        }

        if redact_next && !word.is_empty() {
            out.push_str(REDACTED);
            hidden += 1;
            redact_next = names_a_secret(word);
            continue;
        }

        redact_next = opens_slot(word, slot);

        match redact_word(word) {
            Some(shown) => {
                out.push_str(&shown);
                hidden += 1;
            }
            None => out.push_str(word),
        }
    }

    (out, hidden)
}

fn opens_slot(word: &str, slot: Slot) -> bool {
    let marked = word
        .as_bytes()
        .last()
        .is_some_and(|byte| matches!(byte, b':' | b'='))
        || word.eq_ignore_ascii_case("bearer");

    (marked || matches!(slot, Slot::AnyName)) && names_a_secret(word) && !carries_value(word)
}

fn redact_word(word: &str) -> Option<String> {
    if let Some((name, value)) = split_value(word)
        && names_a_secret(name)
        && !value.is_empty()
    {
        let separator = &word[name.len()..=name.len()];

        return Some(format!("{name}{separator}{REDACTED}"));
    }

    looks_secret(word).then(|| REDACTED.to_owned())
}

fn carries_value(word: &str) -> bool {
    split_value(word).is_some_and(|(_, value)| !value.is_empty())
}

fn split_value(word: &str) -> Option<(&str, &str)> {
    let at = match (word.find('='), word.find(':')) {
        (Some(left), Some(right)) => left.min(right),
        (Some(at), None) | (None, Some(at)) => at,
        (None, None) => return None,
    };

    Some((&word[..at], &word[at + 1..]))
}

fn names_a_secret(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();

    SECRET_NAMES.iter().any(|name| lower.contains(name))
}

fn looks_secret(word: &str) -> bool {
    let core = word.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | '(' | ')'));

    if core.len() > 12 && crate::credential_prefix::credential_prefix(core).is_some() {
        return true;
    }

    if core.len() < 32 || core.contains('/') {
        return false;
    }

    let tokenish = core
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '/' | '=' | '.'));
    let has_digit = core.chars().any(|c| c.is_ascii_digit());
    let has_alpha = core.chars().any(|c| c.is_ascii_alphabetic());

    tokenish && has_digit && has_alpha
}

#[cfg(test)]
mod tests {
    use super::{CREDENTIAL_PREFIXES, Slot, redact_counted, redact_line};

    #[test]
    fn credentials_are_hidden_and_plain_text_kept() {
        assert_eq!(
            redact_line("Authorization: Bearer abc.def.ghi failed"),
            "Authorization: [redacted] [redacted] failed"
        );
        assert_eq!(
            redact_line("using api_key=sk-ant-abcdefghijklmnop now"),
            "using api_key=[redacted] now"
        );
        assert_eq!(
            redact_line("got sk-ant-api03-abcdefghijklmnopqrstuvwx"),
            "got [redacted]"
        );
        assert_eq!(
            redact_line("error: unknown option '--effort'"),
            "error: unknown option '--effort'"
        );
        assert_eq!(
            redact_line("at /Users/zain/projects/markhor/src/main.rs:12"),
            "at /Users/zain/projects/markhor/src/main.rs:12"
        );
    }

    #[test]
    fn marked_slots_leave_prose_about_keys_alone() {
        let prose = "the cache key must be unique";

        assert_eq!(redact_counted(prose, Slot::Marked), (prose.to_owned(), 0));
        assert_eq!(redact_line(prose), "the cache key [redacted] be unique");
        assert_eq!(
            redact_counted("password: hunter2 ok", Slot::Marked),
            ("password: [redacted] ok".to_owned(), 1)
        );
    }

    #[test]
    fn every_listed_prefix_is_hidden_as_a_whole_word() {
        for prefix in CREDENTIAL_PREFIXES {
            let line = format!("got {prefix}abcdefghijklmnop now");

            assert_eq!(redact_line(&line), "got [redacted] now", "{prefix}");
        }
    }
}
