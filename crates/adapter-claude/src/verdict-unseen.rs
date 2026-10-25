/* the chat already shows a prefix of these */
pub fn unseen(parts: &[&str], shown: &str) -> String {
    let mut rest = shown;
    let mut fresh = Vec::new();

    for part in parts {
        if rest.is_empty() {
            fresh.push(*part);
        } else if let Some(after) = rest.strip_prefix(part) {
            rest = after;
        } else if let Some(tail) = part.strip_prefix(rest) {
            fresh.push(tail);
            rest = "";
        } else {
            fresh.push(*part);
            rest = "";
        }
    }

    fresh
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::unseen;

    #[test]
    fn shown_parts_are_dropped_and_the_rest_are_separated() {
        assert_eq!(unseen(&["OK", "done"], "OK"), "done");
        assert_eq!(unseen(&["OK", "done", "bye"], ""), "OK\n\ndone\n\nbye");
        assert_eq!(unseen(&["OK", "done"], "OKdone"), "");
    }

    #[test]
    fn a_part_cut_off_mid_stream_keeps_only_its_tail() {
        assert_eq!(
            unseen(&["Let me look. ", "Hello there!"], "Let me look. Hel"),
            "lo there!"
        );
    }

    #[test]
    fn text_the_history_does_not_match_is_all_kept() {
        assert_eq!(unseen(&["OK", "done"], "something else"), "OK\n\ndone");
    }
}
