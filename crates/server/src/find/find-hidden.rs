use std::sync::OnceLock;

use regex_automata::meta::Regex;

/* a link mark, or a fence mark with its line tail */
const MARKS: &str = r"\]\(|\]:|(?:```|~~~)[^\n]*";

fn marks() -> Option<&'static Regex> {
    static MARKS_REGEX: OnceLock<Option<Regex>> = OnceLock::new();

    MARKS_REGEX.get_or_init(|| Regex::new(MARKS).ok()).as_ref()
}

/* false: shown text counts as the index does */
pub fn hides_match(text: &str, words: &[String]) -> bool {
    /* no pattern: recount everything */
    let Some(marks) = marks() else {
        return true;
    };

    marks.find_iter(text).any(|found| {
        let mark = &text[found.range()];

        !mark.starts_with(['`', '~']) || tail_has_word(&mark[3..], words)
    })
}

/* a fence tail is hidden; non-ASCII may fold into a word */
fn tail_has_word(tail: &str, words: &[String]) -> bool {
    !tail.is_ascii()
        || words.iter().any(|word| {
            tail.as_bytes()
                .windows(word.len())
                .any(|part| part.eq_ignore_ascii_case(word.as_bytes()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn plain_text_and_code_bodies_hide_nothing() {
        assert!(!hides_match("a seq b", &words("seq")));
        assert!(!hides_match("```ts\nlet seq = 1;\n```\n", &words("seq")));
    }

    #[test]
    fn a_fence_language_can_hide_a_match() {
        assert!(hides_match("```TypeScript\nx\n```\n", &words("type")));
        assert!(hides_match("~~~ts\nx\n~~~\n", &words("ts")));
        assert!(hides_match("```é\nx\n```\n", &words("seq")));
    }

    #[test]
    fn a_skipped_recount_never_changes_the_shown_count() {
        use crate::find::count::count_matches;
        use crate::find::visible::visible_text;

        let texts = [
            "Use seq now.\n\n```ts\nlet seq = 1;\n```\nseq again",
            "~~~rust\nfn seq() {}\n~~~\n\n   ```json\n{\"seq\": 1}\n```\n",
            "```\nplain seq\n```\nno info",
            "a `seq` b ``` not a fence ``` seq",
        ];

        for text in texts {
            for word in ["seq", "ts", "json", "rust", "se"] {
                let words = words(word);

                if !hides_match(text, &words) {
                    assert_eq!(
                        count_matches(&visible_text(text), &words),
                        count_matches(text, &words),
                        "{word} in {text:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn links_and_definitions_always_recount() {
        assert!(hides_match("[a](b)", &words("seq")));
        assert!(hides_match("[a]: b", &words("seq")));
    }
}
