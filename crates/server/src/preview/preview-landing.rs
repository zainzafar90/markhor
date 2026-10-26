const MAX_LEN: usize = 2048;

/* where sign-in lands: a path on the slot itself, never another site */
pub fn check_landing(path: &str) -> Result<(), &'static str> {
    if path.len() > MAX_LEN {
        return Err("the path is too long");
    }

    if !path.starts_with('/') || path.starts_with("//") {
        return Err("the path must start with a single slash");
    }

    let plain = path
        .bytes()
        .all(|byte| (0x21..0x7f).contains(&byte) && byte != b'\\');

    if !plain {
        return Err("the path holds a space, backslash or control character");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_on_the_slot_are_accepted() {
        for path in ["/", "/app", "/a/b?x=1&y=%20#top", "/@vite/client"] {
            assert!(check_landing(path).is_ok(), "{path}");
        }
    }

    #[test]
    fn anything_that_could_leave_the_slot_or_split_a_header_is_refused() {
        for path in [
            "",
            "app",
            "//evil.example",
            "/\\evil.example",
            "http://evil.example",
            "/a\r\nSet-Cookie: x=1",
            "/a b",
            "/\u{e9}",
        ] {
            assert!(check_landing(path).is_err(), "{path:?}");
        }

        assert!(check_landing(&format!("/{}", "a".repeat(MAX_LEN))).is_err());
    }
}
