pub(crate) struct OpenQuote {
    pub slashes: usize,
    pub quote: char,
}

/* backslashes before a quote mean nested JSON */
pub(crate) fn open_quote(chars: &[char], at: usize) -> Option<OpenQuote> {
    let slashes = chars[at..].iter().take_while(|c| **c == '\\').count();
    let quote = chars.get(at + slashes).copied()?;

    (quote == '"' || quote == '\'').then_some(OpenQuote { slashes, quote })
}

fn closes_escaped(chars: &[char], at: usize, open: &OpenQuote) -> bool {
    let slashed = chars[at..at + open.slashes].iter().all(|c| *c == '\\');
    let lone = at == 0 || chars[at - 1] != '\\';

    slashed && lone && chars.get(at + open.slashes) == Some(&open.quote)
}

/* index of the closing quote, or the text's end when unclosed */
pub(crate) fn quoted_end(chars: &[char], start: usize, open: &OpenQuote) -> usize {
    let mut at = start;

    while at < chars.len() {
        let c = chars[at];

        if open.slashes > 0 {
            if c == '\\' && closes_escaped(chars, at, open) {
                return at;
            }
        } else if c == '\\' {
            at += 1;
        } else if c == open.quote {
            return at;
        }

        at += 1;
    }

    chars.len()
}

pub(crate) fn is_container_start(c: char) -> bool {
    c == '[' || c == '{'
}

/* brackets nest across lines; an unclosed one runs to the end */
pub(crate) fn container_end(chars: &[char], start: usize) -> usize {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut at = start;

    while at < chars.len() {
        match chars[at] {
            '\\' => at += 1,
            '"' => in_string = !in_string,
            '[' | '{' if !in_string => depth += 1,
            ']' | '}' if !in_string => {
                depth -= 1;

                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }

        at += 1;
    }

    chars.len()
}

pub(crate) fn bare_end(chars: &[char], start: usize, whole_line: bool) -> usize {
    let mut at = start;

    while at < chars.len() && !ends_bare(chars[at], whole_line) {
        at += 1;
    }

    at
}

/* header values never start on the next line */
pub(crate) fn skips(c: char, header: bool) -> bool {
    c == ' ' || c == '\t' || (!header && c.is_whitespace())
}

fn ends_bare(c: char, whole_line: bool) -> bool {
    if whole_line {
        return c == '\n' || c == '\r' || c == '"';
    }

    c.is_whitespace() || "\"',;&}".contains(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_closes_at_its_matching_bracket() {
        let chars: Vec<char> = r#"{"a":["]"],"b":{}}x"#.chars().collect();

        assert_eq!(container_end(&chars, 0), chars.len() - 1);
    }
}
