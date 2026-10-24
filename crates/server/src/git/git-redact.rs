/* drops user:token@ from any URL in the text */
pub fn redact(text: &str) -> String {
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
}
