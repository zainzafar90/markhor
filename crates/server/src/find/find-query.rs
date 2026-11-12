use crate::find::count::fold_text;
use crate::op_error::OpError;

pub const MAX_QUERY_CHARS: usize = 200;
const MAX_WORDS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindQuery {
    pub text: String,
    /* lowercased letter and digit runs, in order */
    pub words: Vec<String>,
}

pub fn parse_find(q: Option<&str>) -> Result<FindQuery, OpError> {
    let text = q.map(str::trim).unwrap_or_default();

    if text.is_empty() || text.chars().count() > MAX_QUERY_CHARS {
        return Err(OpError::invalid("q must be 1 to 200 characters"));
    }

    Ok(FindQuery {
        text: text.to_owned(),
        words: find_words(text),
    })
}

pub fn find_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(MAX_WORDS)
        .map(|word| fold_text(&word.to_lowercase()))
        .collect()
}

/* one FTS5 phrase; words hold no quotes */
pub fn phrase_expression(words: &[String]) -> String {
    format!("\"{}\"*", words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_and_case_split_words_like_the_index() {
        assert_eq!(
            find_words("Queue.filter(\"Item\") — ok"),
            ["queue", "filter", "item", "ok"]
        );
    }

    #[test]
    fn operators_and_quotes_become_plain_phrase_words() {
        let words = find_words(r#""a" OR * NEAR(x)"#);

        assert_eq!(words, ["a", "or", "near", "x"]);
        assert_eq!(phrase_expression(&words), r#""a or near x"*"#);
    }

    #[test]
    fn spaces_never_make_an_empty_word() {
        let words = parse_find(Some("  a   b \t c  ")).unwrap().words;

        assert_eq!(words, ["a", "b", "c"]);
        assert!(find_words("   ").is_empty());
    }

    #[test]
    fn a_query_of_only_symbols_is_valid_but_has_no_words() {
        assert!(parse_find(Some("**")).unwrap().words.is_empty());
    }

    #[test]
    fn query_length_is_validated_in_characters() {
        assert!(parse_find(None).is_err());
        assert!(parse_find(Some("   ")).is_err());
        assert!(parse_find(Some(&"x".repeat(201))).is_err());
        assert_eq!(parse_find(Some(&"é".repeat(200))).unwrap().words.len(), 1);
        assert_eq!(parse_find(Some(" turn 2 ")).unwrap().text, "turn 2");
    }
}
