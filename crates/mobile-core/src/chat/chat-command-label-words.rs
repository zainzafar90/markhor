/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
const KEPT_ESCAPES: [char; 5] = ['"', '\\', '$', '`', '\n'];

pub struct Word {
    pub value: String,
    pub end: usize,
}

fn path_tail(rest: &str) -> bool {
    rest.is_empty() || (rest.starts_with('\\') && !rest.chars().any(char::is_whitespace))
}

fn is_windows_path(value: &str) -> bool {
    let mut chars = value.chars();
    let drive = matches!(
        (chars.next(), chars.next()),
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic()
    );

    if drive && path_tail(&value[2..]) {
        return true;
    }

    (1..=2).any(|dots| {
        let head = value.get(..dots).unwrap_or_default();

        head.len() == dots && head.chars().all(|ch| ch == '.') && path_tail(&value[dots..])
    })
}

/* None: quote or escape left open */
pub fn read_word(text: &str, start: usize) -> Option<Word> {
    let mut value = String::new();
    let mut quote: Option<char> = None;
    let mut index = start;

    while let Some(ch) = text[index..].chars().next() {
        if quote.is_none() && ch.is_whitespace() {
            break;
        }

        if ch == '\\' && quote != Some('\'') {
            let next = text[index + 1..].chars().next()?;
            let in_double = quote == Some('"');
            let literal = (in_double || is_windows_path(&value)) && !KEPT_ESCAPES.contains(&next);

            if literal {
                value.push(ch);
                index += 1;
            } else {
                value.push(next);
                index += 1 + next.len_utf8();
            }

            continue;
        }

        if quote == Some(ch) {
            quote = None;
        } else if quote.is_none() && (ch == '"' || ch == '\'') {
            quote = Some(ch);
        } else {
            value.push(ch);
        }

        index += ch.len_utf8();
    }

    quote.is_none().then_some(Word { value, end: index })
}

pub fn skip_space(text: &str, start: usize) -> usize {
    text.len() - text[start..].trim_start().len()
}

/* None: unbalanced quoting */
pub fn tokenize(text: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut index = skip_space(text, 0);

    while index < text.len() {
        let word = read_word(text, index)?;

        tokens.push(word.value);
        index = skip_space(text, word.end);
    }

    Some(tokens)
}
