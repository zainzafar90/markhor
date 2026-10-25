/* the new-side path of a `diff --git` header; None when it cannot be told */
pub fn header_path(rest: &str, rename_to: Option<&str>) -> Option<String> {
    if let Some(path) = rename_to {
        return Some(unquote(path));
    }

    let side = unquote(new_side(rest)?);

    side.strip_prefix("b/").map(str::to_owned)
}

fn new_side(rest: &str) -> Option<&str> {
    if rest.starts_with('"') {
        return rest.get(quoted_end(rest)? + 1..)?.strip_prefix(' ');
    }

    if let Some(at) = rest.find(" \"b/") {
        return rest.get(at + 1..);
    }

    /* with no rename both sides carry one name, split at the middle */
    let space = rest.len().checked_sub(1)? / 2;
    let old = rest.get(2..space)?;
    let new = rest.get(space + 3..)?;

    (rest.as_bytes().get(space) == Some(&b' ') && old == new).then(|| &rest[space + 1..])
}

/* index of the closing quote of a leading quoted token */
fn quoted_end(text: &str) -> Option<usize> {
    let mut escaped = false;

    for (at, byte) in text.bytes().enumerate().skip(1) {
        match (escaped, byte) {
            (true, _) => escaped = false,
            (false, b'\\') => escaped = true,
            (false, b'"') => return Some(at),
            _ => {}
        }
    }

    None
}

/* git's C-style quoting of names with control or quote characters */
pub fn unquote(token: &str) -> String {
    let Some(inner) = token
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    else {
        return token.to_owned();
    };
    let bytes = inner.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;

    while at < bytes.len() {
        if bytes[at] != b'\\' {
            out.push(bytes[at]);
            at += 1;

            continue;
        }

        let (byte, used) = escape(&bytes[at + 1..]);

        out.push(byte);
        at += 1 + used;
    }

    String::from_utf8_lossy(&out).into_owned()
}

/* the byte after a backslash, and how many bytes it took */
fn escape(rest: &[u8]) -> (u8, usize) {
    match rest.first() {
        Some(b'a') => (7, 1),
        Some(b'b') => (8, 1),
        Some(b'f') => (12, 1),
        Some(b'n') => (b'\n', 1),
        Some(b'r') => (b'\r', 1),
        Some(b't') => (b'\t', 1),
        Some(b'v') => (11, 1),
        Some(digit @ b'0'..=b'3') if rest.len() >= 3 => {
            let octal = |byte: u8| u32::from(byte.wrapping_sub(b'0'));
            let value = octal(*digit) * 64 + octal(rest[1]) * 8 + octal(rest[2]);

            (u8::try_from(value).unwrap_or(b'?'), 3)
        }
        Some(other) => (*other, 1),
        None => (b'\\', 0),
    }
}

#[cfg(test)]
mod tests {
    use super::{header_path, unquote};

    #[test]
    fn plain_header_names_the_one_path_with_spaces() {
        assert_eq!(
            header_path("a/sp ace b/y b/sp ace b/y", None).as_deref(),
            Some("sp ace b/y")
        );
    }

    #[test]
    fn quoted_headers_decode_tabs_and_utf8_octal() {
        assert_eq!(
            header_path(r#""a/tab\tname" "b/tab\tname""#, None).as_deref(),
            Some("tab\tname")
        );
        assert_eq!(
            header_path(r#""a/\303\274n" "b/\303\274n""#, None).as_deref(),
            Some("ün")
        );
        assert_eq!(unquote(r#""q\"x""#), "q\"x");
    }

    #[test]
    fn a_rename_takes_its_path_from_the_rename_line() {
        assert_eq!(
            header_path("a/old name b/new name", Some("new name")).as_deref(),
            Some("new name")
        );
    }

    #[test]
    fn a_header_that_cannot_be_told_is_none_not_a_guess() {
        assert_eq!(header_path("a/one b/two", None), None);
    }

    #[test]
    fn plain_old_side_with_quoted_new_side_is_read() {
        assert_eq!(
            header_path(r#"a/x "b/tab\tname""#, None).as_deref(),
            Some("tab\tname")
        );
    }
}
