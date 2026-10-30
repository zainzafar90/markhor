use markhor_contract::stderr_redact::{Slot, redact_counted};

use crate::git::redact::{may_hold_credentials, redact as redact_url};
use crate::share::redact_embedded::hide_embedded;

pub struct Redacted {
    pub text: String,
    pub hidden: u32,
}

pub fn redact_text(text: &str, home: &str) -> Redacted {
    let mut hidden = 0;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let (line, found) = redact_counted(line, Slot::Marked);
            let (line, embedded) = hide_embedded(&line);

            hidden += found + embedded;

            if !may_hold_credentials(&line) {
                return line;
            }

            let bare = redact_url(&line);

            hidden += u32::from(bare != line);

            bare
        })
        .collect();

    Redacted {
        text: tilde(&lines.join("\n"), home),
        hidden,
    }
}

fn continues_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.')
}

/* /Users/zainab is not /Users/zain */
fn tilde(text: &str, home: &str) -> String {
    let home = home.trim_end_matches('/');

    if home.is_empty() {
        return text.to_owned();
    }

    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.find(home) {
        let after = &rest[at + home.len()..];

        out.push_str(&rest[..at]);

        if after.chars().next().is_some_and(continues_name) {
            out.push_str(home);
        } else {
            out.push('~');
        }

        rest = after;
    }

    out.push_str(rest);

    out
}

#[cfg(test)]
#[path = "share-redact-tests.rs"]
mod tests;
