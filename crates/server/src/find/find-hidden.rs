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

        if !mark.starts_with(['`', '~']) {
            return true;
        }

        let tail = &mark[3..];

        tail_has_word(tail, words)
            || (!tail.trim().is_empty() && ends_phrase_word(&text[..found.start()], words))
    })
}

/* a fence tail is hidden; non-ASCII may fold into a word */
fn tail_has_word(tail: &str, words: &[String]) -> bool {
    !tail.is_ascii() || words.iter().any(|word| has_word(tail.as_bytes(), word))
}

/* empty words match nothing; windows(0) would panic */
fn has_word(bytes: &[u8], word: &str) -> bool {
    !word.is_empty()
        && bytes
            .windows(word.len())
            .any(|part| part.eq_ignore_ascii_case(word.as_bytes()))
}

/* hiding a tail can join a phrase that ends right before it */
fn ends_phrase_word(before: &str, words: &[String]) -> bool {
    let Some((_, leading)) = words.split_last() else {
        return false;
    };
    let before = before.trim_end_matches(|c: char| !c.is_alphanumeric());

    !before.is_ascii() && !leading.is_empty()
        || leading.iter().any(|word| {
            before.len() >= word.len()
                && !word.is_empty()
                && before.as_bytes()[before.len() - word.len()..]
                    .eq_ignore_ascii_case(word.as_bytes())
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

    const BLOCKS: [&str; 14] = [
        "foo\n",
        "bar\n",
        "seq x\n",
        "```ts\n",
        "```\n",
        "~~~ts\n",
        "~~~\n",
        "  ```ts\n",
        "`foo` bar\n",
        "[a](u) foo\n",
        "[a]: u\n",
        "Ünï foo\n",
        "foo ```ts bar\n",
        "foo, \n",
    ];

    const QUERIES: [&str; 12] = [
        "seq", "ts", "se", "foo", "bar", "foo bar", "seq ts", "bar foo", "foo ts", "foo b",
        "seq x", "a b",
    ];

    #[test]
    fn a_skipped_recount_never_changes_the_shown_count() {
        use crate::find::count::count_matches;
        use crate::find::visible::visible_text;

        let mut texts = Vec::new();

        for one in BLOCKS {
            for two in BLOCKS {
                for three in BLOCKS {
                    texts.push(format!("{one}{two}{three}"));
                }
            }
        }

        for text in &texts {
            for query in QUERIES {
                let words = words(query);

                if !hides_match(text, &words) {
                    assert_eq!(
                        count_matches(&visible_text(text), &words),
                        count_matches(text, &words),
                        "{query} in {text:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_phrase_straddling_a_fence_tag_recounts() {
        assert!(hides_match("foo\n```ts\nbar\n```", &words("foo bar")));
        assert!(hides_match("foo\n~~~ts\nbar\n~~~", &words("foo bar")));
        assert!(!hides_match("see\n```ts\nbar\n```", &words("foo bar")));
    }

    #[test]
    fn links_and_definitions_always_recount() {
        assert!(hides_match("[a](b)", &words("seq")));
        assert!(hides_match("[a]: b", &words("seq")));
    }
}
