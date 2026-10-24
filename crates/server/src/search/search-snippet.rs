pub const MATCH_START: char = '\u{E000}';
pub const MATCH_END: char = '\u{E001}';

const SNIPPET_CHARS: usize = 200;
const CONTEXT_BEFORE: usize = 60;

/* input is FTS5 highlight() output with these markers */
pub fn snippet(highlighted: &str) -> String {
    let mut plain = Vec::new();
    let mut first_match = None;

    for c in highlighted.chars() {
        if c == MATCH_START && first_match.is_none() {
            first_match = Some(plain.len());
        }

        if c != MATCH_START && c != MATCH_END {
            plain.push(c);
        }
    }

    if plain.len() <= SNIPPET_CHARS {
        return plain.into_iter().collect();
    }

    let wanted = first_match.unwrap_or(0).saturating_sub(CONTEXT_BEFORE);
    let start = wanted.min(plain.len() - SNIPPET_CHARS);

    plain[start..start + SNIPPET_CHARS].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(text: &str) -> String {
        format!("{MATCH_START}{text}{MATCH_END}")
    }

    #[test]
    fn short_text_is_returned_whole_without_markers() {
        assert_eq!(snippet(&format!("a {} b", marked("hit"))), "a hit b");
    }

    #[test]
    fn long_text_is_cut_around_the_first_match() {
        let text = format!(
            "{}{} tail{}",
            "x".repeat(500),
            marked("needle"),
            "y".repeat(500)
        );
        let cut = snippet(&text);

        assert_eq!(cut.chars().count(), 200);
        assert!(cut.contains("needle"));
        assert!(cut.starts_with(&"x".repeat(60)));
    }

    #[test]
    fn a_match_near_the_end_keeps_a_full_window() {
        let text = format!("{}{}", "é".repeat(400), marked("end"));
        let cut = snippet(&text);

        assert_eq!(cut.chars().count(), 200);
        assert!(cut.ends_with("end"));
    }
}
