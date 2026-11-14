/* mirrors the server limits in the show-and-suggest spec */
pub const MAX_FILES: usize = 4;
pub const MAX_CAPTION: usize = 200;
pub const MAX_RECAP: usize = 300;
pub const MAX_QUESTION: usize = 100;
pub const MAX_REPLIES: usize = 2;
pub const MAX_REPLY: usize = 24;

/* trimmed text within the limit, else None */
pub fn bounded_text(value: &str, max: usize) -> Option<String> {
    let text = value.trim();
    let size = text.chars().count();

    (size != 0 && size <= max).then(|| text.to_owned())
}

fn has_drive(path: &str) -> bool {
    let mut chars = path.chars();

    matches!((chars.next(), chars.next()), (Some(first), Some(':')) if first.is_ascii_alphabetic())
}

pub fn is_relative_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains(['\0', '\\']) {
        return false;
    }

    !has_drive(path) && !path.split('/').any(|part| part == "..")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_must_stay_relative_and_inside() {
        assert!(is_relative_path("shots/a.png"));

        for bad in ["", "/etc/x", "a/../b", "C:x", "a\\b", "a\0b"] {
            assert!(!is_relative_path(bad), "{bad:?}");
        }
    }

    #[test]
    fn text_counts_characters_after_trimming() {
        assert_eq!(bounded_text("  hi  ", 2).as_deref(), Some("hi"));
        assert_eq!(
            bounded_text("\u{1F600}\u{1F600}", 2).as_deref(),
            Some("\u{1F600}\u{1F600}")
        );
        assert_eq!(bounded_text("abc", 2), None);
        assert_eq!(bounded_text("   ", 5), None);
    }
}
