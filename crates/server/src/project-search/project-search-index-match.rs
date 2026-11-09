use regex_automata::meta::{Cache, Config, Regex};
use regex_automata::util::syntax;
use regex_automata::{Input, Match};

use crate::op_error::OpError;
use crate::project_search::request::SearchRequest;

/* bounds the compiled size of a hostile pattern */
const NFA_LIMIT: usize = 4 * 1024 * 1024;

pub struct Matcher {
    regex: Regex,
}

impl Matcher {
    /* ASCII classes and folding, as git grep -P in C */
    pub fn new(request: &SearchRequest) -> Result<Self, OpError> {
        let body = if request.regex {
            request.text.clone()
        } else {
            regex_syntax::escape(&request.text)
        };
        let pattern = if request.whole_word {
            format!(r"\b{{start-half}}(?:{body})\b{{end-half}}")
        } else {
            body
        };
        let syntax = syntax::Config::new()
            .unicode(false)
            .utf8(false)
            .case_insensitive(!request.case_sensitive)
            .multi_line(true);
        let regex = Regex::builder()
            .syntax(syntax)
            .configure(Config::new().nfa_size_limit(Some(NFA_LIMIT)))
            .build(&pattern)
            .map_err(|error| OpError::invalid(format!("invalid regular expression: {error}")))?;

        Ok(Self { regex })
    }

    pub fn cache(&self) -> Cache {
        self.regex.create_cache()
    }

    pub fn is_match(&self, cache: &mut Cache, text: &[u8]) -> bool {
        let input = Input::new(text).earliest(true);

        self.regex.search_with(cache, &input).is_some()
    }

    /* (line, byte column, bytes) tuples, up to max */
    pub fn lines(
        &self,
        cache: &mut Cache,
        text: &[u8],
        max: usize,
        emit: &mut impl FnMut(u32, usize, &[u8]),
    ) {
        let mut from = 0;
        let mut counted = 0;
        let mut number = 1u32;
        let mut sent = 0;

        while from < text.len() && sent < max {
            let input = Input::new(text).span(from..text.len());
            let Some(found) = self.regex.search_with(cache, &input) else {
                return;
            };
            let start = line_start(text, found.start());
            let end = line_end(text, found.start());

            from = end + 1;

            let line = &text[start..end];
            let Some(inside) = self.in_line(cache, line) else {
                continue;
            };

            number += newlines(&text[counted..start]);
            counted = start;
            sent += 1;
            emit(number, inside.start() + 1, line);
        }
    }

    fn in_line(&self, cache: &mut Cache, line: &[u8]) -> Option<Match> {
        self.regex.search_with(cache, &Input::new(line))
    }
}

fn line_start(text: &[u8], at: usize) -> usize {
    text[..at]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |newline| newline + 1)
}

fn line_end(text: &[u8], at: usize) -> usize {
    text[at..]
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(text.len(), |newline| at + newline)
}

fn newlines(text: &[u8]) -> u32 {
    u32::try_from(text.iter().filter(|byte| **byte == b'\n').count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "project-search-index-match-tests.rs"]
mod tests;
