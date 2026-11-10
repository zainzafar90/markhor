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

/* relative path inside the chat folder, else None */
#[uniffi::export]
pub fn chat_file_link(target: String) -> Option<String> {
    let trimmed = bare(target.trim());
    let relative = trimmed.strip_prefix("./").unwrap_or(trimmed);

    if relative.contains(':') {
        return None;
    }

    file_path(relative).ok()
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
