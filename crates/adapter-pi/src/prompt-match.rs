/* the server's first-turn reference line prefix */
const REFERENCE_LINE: &str = "Reference (read-only): ";

/* pi saved the receipt text, maybe reference-prefixed */
pub fn same_prompt(saved: &str, sent: &str) -> bool {
    if saved == sent {
        return true;
    }

    let Some(head) = saved
        .strip_suffix(sent)
        .and_then(|head| head.strip_suffix("\n\n"))
    else {
        return false;
    };

    !head.is_empty()
        && head
            .split('\n')
            .all(|line| line.starts_with(REFERENCE_LINE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_lines_before_the_prompt_still_match() {
        let saved = "Reference (read-only): /a — hint\nReference (read-only): /b\n\ngo";

        assert!(same_prompt("go", "go"));
        assert!(same_prompt(saved, "go"));
    }

    #[test]
    fn any_other_text_around_the_prompt_does_not() {
        for saved in [
            "go on",
            "\n\ngo",
            "Reference (read-only): /a\ngo",
            "Note\nReference (read-only): /a\n\ngo",
            "Reference (read-only): /a\n\nlet go",
        ] {
            assert!(!same_prompt(saved, "go"), "{saved:?}");
        }
    }
}
