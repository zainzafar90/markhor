use crate::find::hidden::marks;

/* a link mark: hides_match is always true */
pub const ALWAYS_HIDES: &str = "](";

/* hides_match reads this exactly as the reply */
pub fn hidden_marks(text: &str) -> String {
    let Some(marks) = marks() else {
        return ALWAYS_HIDES.to_owned();
    };
    let first_wide = text.bytes().position(|byte| !byte.is_ascii());
    let mut kept = String::new();

    for found in marks.find_iter(text) {
        let mark = &text[found.range()];

        if !mark.starts_with(['`', '~']) || !mark.is_ascii() {
            return ALWAYS_HIDES.to_owned();
        }

        let before = text[..found.start()].trim_end_matches(|c: char| !c.is_alphanumeric());
        let word = before.trim_end_matches(|c: char| c.is_ascii_alphanumeric());

        kept.push('\n');

        if first_wide.is_some_and(|at| at < before.len()) {
            kept.push('é');
        }

        kept.push_str(&before[word.len()..]);
        kept.push('\n');
        kept.push_str(mark);
    }

    kept
}

#[cfg(test)]
#[path = "find-hidden-marks-tests.rs"]
mod tests;
