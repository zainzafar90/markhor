use markhor_contract::stderr_redact::CREDENTIAL_PREFIXES;

/* these start ordinary words, so they need a word start and a long run */
const WORD_LIKE: [&str; 4] = ["sk-", "eyJ", "xox", "AKIA"];
const MIN_TOKEN: usize = 12;

/* false: redact would change nothing */
pub fn may_hold_credentials(text: &str) -> bool {
    text.contains("://")
        || CREDENTIAL_PREFIXES
            .iter()
            .any(|prefix| text.contains(prefix))
}

/* drops user:token@ from any URL and bare host tokens */
pub fn redact(text: &str) -> String {
    redact_tokens(&redact_urls(text))
}

fn redact_urls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(index) = rest.find("://") {
        let (head, tail) = rest.split_at(index + 3);
        let authority_end = tail
            .find(|c: char| c == '/' || c.is_whitespace())
            .unwrap_or(tail.len());

        out.push_str(head);
        rest = match tail[..authority_end].rfind('@') {
            Some(at) => &tail[at + 1..],
            None => tail,
        };
    }

    out.push_str(rest);

    out
}

/* one pass over the text, so a long line of tokens costs its length */
fn redact_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;

    while at < text.len() {
        let rest = &text[at..];
        let after_word = text[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        let run = token_run(rest, after_word);

        if run > 0 {
            out.push_str("***");
            at += run;

            continue;
        }

        let Some(next) = rest.chars().next() else {
            break;
        };

        out.push(next);
        at += next.len_utf8();
    }

    out
}

/* the length of a token that starts here, else 0 */
fn token_run(rest: &str, after_word: bool) -> usize {
    let Some(prefix) = CREDENTIAL_PREFIXES
        .iter()
        .find(|prefix| rest.starts_with(**prefix))
    else {
        return 0;
    };
    let body = &rest[prefix.len()..];
    let end = body
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-')))
        .unwrap_or(body.len());

    let run = prefix.len() + end;

    match WORD_LIKE.contains(prefix) && (after_word || run <= MIN_TOKEN) {
        true => 0,
        false => run,
    }
}

#[cfg(test)]
mod tests {
    use super::redact;

    #[test]
    fn redact_drops_credentials_from_urls() {
        assert_eq!(
            redact("fatal: https://zain:ghp_x@github.com/z/r.git denied"),
            "fatal: https://github.com/z/r.git denied"
        );
        assert_eq!(
            redact("ssh://git@host/x and no url"),
            "ssh://host/x and no url"
        );
        assert_eq!(redact("plain"), "plain");
    }

    #[test]
    fn redact_masks_a_bare_token_in_text() {
        assert_eq!(
            redact("token ghp_abcDEF123456 was refused; github_pat_11AB_cd too."),
            "token *** was refused; *** too."
        );
    }

    #[test]
    fn redact_masks_a_minted_device_token_in_git_error_output() {
        let token = crate::access::device_token::new_device_token()
            .map(|minted| minted.token)
            .unwrap_or_default();
        let shown = redact(&format!("fatal: bad header `{token}` refused"));

        assert!(token.starts_with("markhor_"));
        assert_eq!(shown, "fatal: bad header `***` refused");
    }

    #[test]
    fn redact_masks_every_listed_prefix_but_not_words_that_contain_one() {
        assert_eq!(
            redact("auth sk-ant-api03-abcdefghij glpat-abcdefghijkl1234 AKIAABCDEFGHIJKLMNOP end"),
            "auth *** *** *** end"
        );
        assert_eq!(
            redact("ghu_abcdefghijkl1234 ghs_abcdefghijkl1234"),
            "*** ***"
        );
        assert_eq!(
            redact("fatal: bad disk-usage flag; task-12345678901234567890 and sk-learn"),
            "fatal: bad disk-usage flag; task-12345678901234567890 and sk-learn"
        );
    }
}
