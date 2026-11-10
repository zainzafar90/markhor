use pulldown_cmark::{Event, Options, Parser};

/* char ranges the parser reads as math */
pub fn math_spans(source: &str) -> Vec<(usize, usize)> {
    Parser::new_ext(source, Options::ENABLE_MATH)
        .into_offset_iter()
        .filter(|(event, _)| matches!(event, Event::InlineMath(_) | Event::DisplayMath(_)))
        .map(|(_, range)| {
            let start = source[..range.start].chars().count();

            (start, start + source[range].chars().count())
        })
        .collect()
}

/* an unclosed dollar opener swallows the rest */
pub fn opens_math(text: &[char], at: usize) -> bool {
    match text.get(at + 1) {
        Some('$') => true,
        Some(next) => !next.is_whitespace() && !next.is_ascii_digit(),
        None => false,
    }
}
