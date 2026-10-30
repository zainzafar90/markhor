use markhor_contract::ids::ConversationId;

use crate::op_error::OpError;

const MAX_QUERY_CHARS: usize = 200;
const DEFAULT_LIMIT: u32 = 20;
const MAX_LIMIT: u32 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchQuery {
    pub text: String,
    pub match_expression: String,
    pub conversation_id: Option<ConversationId>,
    pub limit: u32,
}

pub fn parse_search(
    q: Option<&str>,
    conversation_id: Option<ConversationId>,
    limit: Option<u32>,
) -> Result<SearchQuery, OpError> {
    let text = q.map(str::trim).unwrap_or_default();

    if text.is_empty() || text.chars().count() > MAX_QUERY_CHARS {
        return Err(OpError::invalid("q must be 1 to 200 characters"));
    }

    let limit = limit.unwrap_or(DEFAULT_LIMIT);

    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(OpError::invalid("limit must be 1 to 50"));
    }

    Ok(SearchQuery {
        text: text.to_owned(),
        match_expression: match_expression(text),
        conversation_id,
        limit,
    })
}

/* each word a quoted FTS5 prefix; never syntax */
pub fn match_expression(text: &str) -> String {
    text.split_whitespace()
        .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_become_quoted_prefix_terms() {
        assert_eq!(match_expression("  flaky   test "), r#""flaky"* "test"*"#);
    }

    #[test]
    fn quotes_and_operators_stay_inside_string_literals() {
        assert_eq!(
            match_expression(r#"a"b NEAR(x y) col:z * OR"#),
            r#""a""b"* "NEAR(x"* "y)"* "col:z"* "*"* "OR"*"#
        );
    }

    #[test]
    fn query_length_and_limit_are_validated() {
        let long = "x".repeat(201);

        assert!(parse_search(None, None, None).is_err());
        assert!(parse_search(Some("   "), None, None).is_err());
        assert!(parse_search(Some(&long), None, None).is_err());
        assert!(parse_search(Some("ok"), None, Some(0)).is_err());
        assert!(parse_search(Some("ok"), None, Some(51)).is_err());
        assert_eq!(parse_search(Some(" ok "), None, None).unwrap().limit, 20);
        assert_eq!(parse_search(Some(" ok "), None, None).unwrap().text, "ok");
        assert_eq!(
            parse_search(Some(&"é".repeat(200)), None, Some(50))
                .unwrap()
                .limit,
            50
        );
    }
}
