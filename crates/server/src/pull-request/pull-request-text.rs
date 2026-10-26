use crate::git::redact::redact;

/* redact first so cut secrets cannot survive */
pub fn clean(text: &str, max: usize) -> (String, bool) {
    let mut kept = redact(text);

    if kept.len() <= max {
        return (kept, false);
    }

    let mut end = max;

    while !kept.is_char_boundary(end) {
        end -= 1;
    }

    kept.truncate(end);

    (kept, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_that_crosses_the_cut_is_removed_whole() {
        let text = format!("{}ghp_abcdefghijklmnop tail", "x".repeat(10));
        let (kept, cut) = clean(&text, 16);

        assert!(cut);
        assert!(!kept.contains("ghp_"), "{kept}");
        assert!(!kept.contains("abcdef"), "{kept}");
    }

    #[test]
    fn short_text_is_kept_and_not_marked_cut() {
        assert_eq!(clean("fine", 16), ("fine".to_owned(), false));
    }

    #[test]
    fn a_cut_never_splits_a_multibyte_character() {
        let (kept, cut) = clean("ééééé", 5);

        assert!(cut);
        assert_eq!(kept, "éé");
    }

    #[test]
    fn credentials_inside_urls_are_dropped() {
        let (kept, _) = clean("see https://zain:secret@github.com/z/r", 200);

        assert_eq!(kept, "see https://github.com/z/r");
    }
}
