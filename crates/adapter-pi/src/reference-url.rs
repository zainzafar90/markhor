/* None: pi would read it differently or fail */
pub fn file_url_path(url: &str) -> Option<String> {
    let cleaned: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();

    let trimmed = cleaned.trim_end_matches(|c: char| c <= ' ');
    let rest = trimmed.strip_prefix("file://")?;
    let (host, path) = rest.split_at(rest.find('/')?);

    if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
        return None;
    }

    if path.contains(['\\', '?', '#', '|']) || path.chars().any(char::is_control) {
        return None;
    }

    if path.split('/').any(drive_like) {
        return None;
    }

    /* WHATWG ".." pops empty segments; Rust collapses them */
    if path.contains("//") {
        return None;
    }

    decoded(path)
}

/* WHATWG never pops a leading drive letter */
fn drive_like(segment: &str) -> bool {
    let bytes = segment.as_bytes();

    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/* decodeURIComponent; pi rejects encoded slashes */
fn decoded(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;

    while at < bytes.len() {
        if bytes[at] != b'%' {
            out.push(bytes[at]);
            at += 1;

            continue;
        }

        let hex = std::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
        let byte = u8::from_str_radix(hex, 16).ok()?;

        if matches!(byte, b'/' | 0) {
            return None;
        }

        out.push(byte);
        at += 3;
    }

    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_decode_like_node() {
        assert_eq!(
            file_url_path("file:///r/%72efs").as_deref(),
            Some("/r/refs")
        );

        assert_eq!(file_url_path("file://localhost/a").as_deref(), Some("/a"));
        assert_eq!(file_url_path("file:///a%20b ").as_deref(), Some("/a b"));
        assert_eq!(file_url_path("file:///a\tb").as_deref(), Some("/ab"));
        assert_eq!(file_url_path("file:///%E2%82%AC").as_deref(), Some("/€"));
    }

    #[test]
    fn forms_pi_reads_differently_are_refused() {
        for url in [
            "file://host/a",
            "file://localhost:80/a",
            "file://user@/a",
            "file:///a%2Fb",
            "file:///a%00",
            "file:///a%zz",
            "file:///a%e2",
            "file:///a%",
            "file:///a\\b",
            "file:///a?q",
            "file:///a#f",
            "file:///c|/a",
            "file:///c:/../refs/a.ts",
            "file:///a/../C:/../x",
            "file:///c:x/../y",
            "file://",
            "file:///refs//../a.ts",
            "file:///refs//%2e%2e/a.ts",
            "file:///refs//%2E%2E/a.ts",
            "file:////refs/a.ts",
            "file:///a//b",
        ] {
            assert_eq!(file_url_path(url), None, "{url}");
        }
    }
}
