/* whole words in order, the last one a prefix */
pub fn count_matches(text: &str, words: &[String]) -> u32 {
    let Some((first, rest)) = words.split_first() else {
        return 0;
    };
    let lower = text.to_lowercase();
    let mut count = 0;
    let mut from = 0;

    while let Some(found) = lower[from..].find(first.as_str()) {
        let start = from + found;

        match phrase_end(&lower, start, first, rest) {
            Some(end) => {
                count += 1;
                from = end;
            }
            None => from = start + first.len(),
        }
    }

    count
}

fn starts_word(lower: &str, at: usize) -> bool {
    !lower[..at]
        .chars()
        .next_back()
        .is_some_and(char::is_alphanumeric)
}

fn ends_word(lower: &str, at: usize) -> bool {
    !lower[at..]
        .chars()
        .next()
        .is_some_and(char::is_alphanumeric)
}

fn phrase_end(lower: &str, start: usize, first: &str, rest: &[String]) -> Option<usize> {
    if !starts_word(lower, start) {
        return None;
    }

    let mut end = start + first.len();

    for word in rest {
        if !ends_word(lower, end) {
            return None;
        }

        end += lower[end..].find(char::is_alphanumeric)?;

        if !lower[end..].starts_with(word.as_str()) {
            return None;
        }

        end += word.len();
    }

    Some(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find::query::find_words;

    fn count(text: &str, query: &str) -> u32 {
        count_matches(text, &find_words(query))
    }

    #[test]
    fn a_single_word_matches_word_starts_ignoring_case() {
        assert_eq!(count("Queue the queued QUEUE; requeue", "queue"), 3);
    }

    #[test]
    fn words_in_a_phrase_must_be_adjacent_and_whole() {
        assert_eq!(count("turn 2, turn 20, turn-2 and turns 2", "turn 2"), 3);
        assert_eq!(count("the queue filter", "queue filter"), 1);
        assert_eq!(count("filter queue", "queue filter"), 0);
        assert_eq!(count("queue.filter(x)", "queue.filter"), 1);
    }

    #[test]
    fn matches_never_overlap() {
        assert_eq!(count("a a a a", "a a"), 2);
    }

    #[test]
    fn unicode_text_is_counted_on_char_boundaries() {
        assert_eq!(count("Ünïcode ünïcode café", "ÜNÏ"), 2);
        assert_eq!(count("日本語 テキスト", "テキスト"), 1);
    }

    #[test]
    fn no_words_match_nothing() {
        assert_eq!(count_matches("anything", &[]), 0);
    }
}
