use crate::files::files_path::file_path;

/* drops #L12 and :12:3 suffixes */
fn bare(target: &str) -> &str {
    let no_fragment = target.split('#').next().unwrap_or_default();
    let mut rest = no_fragment;

    while let Some((head, tail)) = rest.rsplit_once(':') {
        if tail.is_empty() || !tail.bytes().all(|byte| byte.is_ascii_digit()) {
            break;
        }

        rest = head;
    }

    rest
}

/* one pass; bad escape or non-UTF-8 is None */
fn decode_once(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] != b'%' {
            out.push(bytes[index]);
            index += 1;
            continue;
        }

        let hex = text.get(index + 1..index + 3)?;
        out.push(u8::from_str_radix(hex, 16).ok()?);
        index += 3;
    }

    String::from_utf8(out).ok()
}

/* relative path inside the chat folder, else None */
#[uniffi::export]
pub fn chat_file_link(target: String) -> Option<String> {
    let trimmed = bare(target.trim());
    let relative = trimmed.strip_prefix("./").unwrap_or(trimmed);

    if relative.contains(':') {
        return None;
    }

    file_path(&decode_once(relative)?).ok()
}

#[cfg(test)]
mod tests {
    use super::chat_file_link;

    fn link(target: &str) -> Option<String> {
        chat_file_link(target.to_owned())
    }

    #[test]
    fn relative_paths_resolve() {
        assert_eq!(link("src/main.rs"), Some("src/main.rs".to_owned()));
        assert_eq!(link("./src/main.rs#L12"), Some("src/main.rs".to_owned()));
        assert_eq!(link("src/main.rs:12:3"), Some("src/main.rs".to_owned()));
    }

    #[test]
    fn encoded_paths_decode_once() {
        assert_eq!(
            link("docs/My%20Guide.md"),
            Some("docs/My Guide.md".to_owned())
        );
        assert_eq!(link("a%2520b.md"), Some("a%20b.md".to_owned()));
        assert_eq!(
            link("docs/My%20Guide.md:12"),
            Some("docs/My Guide.md".to_owned())
        );
        assert_eq!(link("README.md:12"), Some("README.md".to_owned()));
    }

    #[test]
    fn bad_or_hostile_escapes_are_refused() {
        for target in [
            "a%zz.md",
            "a%2",
            "a%",
            "%ff.md",
            "a%00b",
            "a/%2e%2e/b",
            "%2e%2e/x",
            "a%5Cb",
            "%2Fetc/passwd",
        ] {
            assert_eq!(link(target), None, "{target}");
        }
    }

    #[test]
    fn escapes_and_schemes_are_refused() {
        for target in [
            "../x",
            "a/../../x",
            "/etc/passwd",
            "https://a.test/x",
            "file:///x",
            "a\\b",
            "",
            "#L3",
        ] {
            assert_eq!(link(target), None, "{target}");
        }
    }
}
