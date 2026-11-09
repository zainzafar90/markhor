use std::path::PathBuf;

use serde::Deserialize;

use crate::files::read::relative_file;
use crate::op_error::OpError;

pub const MAX_QUERY_CHARS: usize = 256;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchParams {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default, rename = "case")]
    pub case_sensitive: bool,
    #[serde(default, rename = "word")]
    pub whole_word: bool,
    #[serde(default)]
    pub regex: bool,
    #[serde(default, rename = "in")]
    pub within: Option<String>,
    /* search the project's reference folders instead */
    #[serde(default)]
    pub refs: bool,
}

/* one line, max 256 chars, filter inside root */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchRequest {
    pub text: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub within: Option<PathBuf>,
}

impl SearchParams {
    pub fn validate(self) -> Result<SearchRequest, OpError> {
        let text = self.q.unwrap_or_default();

        check_text(&text)?;

        let within = match self.within.as_deref() {
            None | Some("") => None,
            Some(path) => Some(relative_file(path)?),
        };

        Ok(SearchRequest {
            text,
            case_sensitive: self.case_sensitive,
            whole_word: self.whole_word,
            regex: self.regex,
            within,
        })
    }
}

fn check_text(text: &str) -> Result<(), OpError> {
    if text.trim().is_empty() {
        return Err(OpError::invalid("type something to search for"));
    }

    if text.chars().count() > MAX_QUERY_CHARS {
        return Err(OpError::invalid(format!(
            "a search is at most {MAX_QUERY_CHARS} characters"
        )));
    }

    if text.contains(['\0', '\n', '\r']) {
        return Err(OpError::invalid("a search is one line of text"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(q: &str) -> SearchParams {
        SearchParams {
            q: Some(q.to_owned()),
            case_sensitive: false,
            whole_word: false,
            regex: false,
            within: None,
            refs: false,
        }
    }

    #[test]
    fn a_plain_query_passes_through_unchanged_including_edge_spaces() {
        let request = params(" foo ").validate().unwrap();

        assert_eq!(request.text, " foo ");
        assert!(request.within.is_none());
    }

    #[test]
    fn dashes_and_shell_syntax_are_just_text() {
        for text in ["-rf", "--help", "$(touch x)", "`id`", "a; b", "-e foo"] {
            assert_eq!(params(text).validate().unwrap().text, text);
        }
    }

    #[test]
    fn empty_blank_multiline_and_nul_queries_are_refused() {
        for text in ["", "   ", "a\nb", "a\rb", "a\0b"] {
            assert!(params(text).validate().is_err(), "{text:?}");
        }

        let none = SearchParams {
            q: None,
            ..params("x")
        };

        assert!(none.validate().is_err());
    }

    #[test]
    fn a_query_over_256_characters_is_refused_but_256_passes() {
        assert!(params(&"é".repeat(256)).validate().is_ok());
        assert!(params(&"é".repeat(257)).validate().is_err());
    }

    #[test]
    fn a_folder_filter_must_stay_inside_the_root() {
        for within in ["../x", "/etc", "a/../../b", "a\0b"] {
            let mut bad = params("x");

            bad.within = Some(within.to_owned());

            assert!(bad.validate().is_err(), "{within:?}");
        }

        let mut good = params("x");

        good.within = Some("./src/ui".to_owned());

        assert_eq!(
            good.validate().unwrap().within,
            Some(PathBuf::from("src/ui"))
        );
    }

    #[test]
    fn an_empty_folder_filter_means_the_whole_root() {
        let mut empty = params("x");

        empty.within = Some(String::new());

        assert!(empty.validate().unwrap().within.is_none());
    }
}
