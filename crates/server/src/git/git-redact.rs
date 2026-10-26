const TOKEN_PREFIXES: &[&str] = &["github_pat_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"];

/* false: redact would change nothing */
pub fn may_hold_credentials(text: &str) -> bool {
    text.contains("://") || TOKEN_PREFIXES.iter().any(|prefix| text.contains(prefix))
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

fn redact_tokens(text: &str) -> String {
    let mut out = text.to_owned();

    for prefix in TOKEN_PREFIXES {
        let mut from = 0;

        while let Some(found) = out[from..].find(prefix) {
            let start = from + found;
            let body = start + prefix.len();
            let end = out[body..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .map_or(out.len(), |offset| body + offset);

            out.replace_range(start..end, "***");
            from = start + 3;
        }
    }

    out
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
}
