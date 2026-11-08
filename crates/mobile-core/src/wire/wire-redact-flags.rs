use crate::wire::wire_redact_keyed::is_credential;

const HIDDEN: &str = "[hidden]";

fn is_flag_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t'
}

fn run_end(chars: &[char], from: usize, keep: impl Fn(char) -> bool) -> usize {
    chars[from..]
        .iter()
        .position(|c| !keep(*c))
        .map_or(chars.len(), |offset| from + offset)
}

/* an unclosed quote hides to the line's end */
fn piece_end(chars: &[char], start: usize) -> usize {
    let first = chars[start];

    if first == '"' || first == '\'' {
        let body = run_end(chars, start + 1, |c| c != first && c != '\n' && c != '\r');

        return if chars.get(body) == Some(&first) {
            body + 1
        } else {
            body
        };
    }

    run_end(chars, start, |c| {
        !c.is_whitespace() && c != '"' && c != '\''
    })
}

/* None when it looks like a flag; the shell joins touching pieces */
fn flag_value_end(chars: &[char], start: usize) -> Option<usize> {
    let first = *chars.get(start)?;

    if first == '-' || first.is_whitespace() {
        return None;
    }

    let mut end = piece_end(chars, start);

    while chars.get(end).is_some_and(|c| !c.is_whitespace()) {
        end = piece_end(chars, end);
    }

    Some(end)
}

/* --flag value, space separated; --flag=value is mask_keyed's */
pub fn mask_flags(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;

    while at < chars.len() {
        let starts_flag = chars[at] == '-'
            && chars.get(at + 1) == Some(&'-')
            && (at == 0 || !is_flag_char(chars[at - 1]));

        if !starts_flag {
            out.push(chars[at]);
            at += 1;
            continue;
        }

        let name_end = run_end(&chars, at + 2, is_flag_char);
        let value = run_end(&chars, name_end, is_blank);
        let name: String = chars[at + 2..name_end].iter().collect();
        let end = (value > name_end && is_credential(&name))
            .then(|| flag_value_end(&chars, value))
            .flatten();

        out.extend(&chars[at..value]);
        at = value;

        if let Some(end) = end {
            out.push_str(HIDDEN);
            at = end;
        }
    }

    out
}
