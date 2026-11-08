/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
use crate::chat::chat_command_label_words::{read_word, skip_space};

const MAX_SEGMENTS: usize = 64;
const SETUP: [&str; 6] = ["cd", "pushd", "popd", "source", "unset", "export"];
const POWERSHELL_SETUP: [&str; 3] = ["set-location", "push-location", "pop-location"];
const ENV_FLAGS: [&str; 6] = [
    "-0",
    "--null",
    "-i",
    "--ignore-environment",
    "--debug",
    "-v",
];
const SUDO_FLAGS: [&str; 9] = [
    "-A",
    "--askpass",
    "-b",
    "--background",
    "-E",
    "-H",
    "-i",
    "-n",
    "-S",
];
const ENV_VALUED: [&str; 6] = ["-C", "--chdir", "-S", "--split-string", "-u", "--unset"];
const SUDO_VALUED: [&str; 8] = [
    "-C",
    "--close-from",
    "-D",
    "--chdir",
    "-g",
    "--group",
    "-u",
    "--user",
];

fn without_comments(text: &str) -> &str {
    let mut rest = text;

    loop {
        let trimmed = rest.trim_start();

        if !trimmed.starts_with('#') {
            return trimmed;
        }

        rest = trimmed.find('\n').map_or("", |at| &trimmed[at + 1..]);
    }
}

/* quotes, $( ) and ${ } hide separators */
fn cut_first_segment(text: &str) -> Option<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];
        let next = chars.get(index + 1).copied();
        let opens = ch == '$' && matches!(next, Some('(' | '{'));
        let double_and = ch == '&' && next == Some('&');

        if ch == '\\' && quote != Some('\'') {
            index += 1;
        } else if let Some(open) = quote {
            quote = (ch != open).then_some(open);
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if opens || ch == '(' {
            depth += 1;
            index += usize::from(opens);
        } else if (ch == ')' || ch == '}') && depth > 0 {
            depth -= 1;
        } else if depth == 0 && (double_and || ch == ';' || ch == '\n') {
            let rest_at = (index + if double_and { 2 } else { 1 }).min(chars.len());

            return Some((
                chars[..index].iter().collect(),
                chars[rest_at..].iter().collect(),
            ));
        }

        index += 1;
    }

    None
}

fn is_setup(segment: &str) -> bool {
    let word = read_word(segment, skip_space(segment, 0)).map(|word| word.value);
    let word = word.unwrap_or_default();

    SETUP.contains(&word.as_str()) || POWERSHELL_SETUP.contains(&word.to_lowercase().as_str())
}

/* setup-only scripts keep their text */
pub fn without_setup(command: &str) -> String {
    let mut current = without_comments(command).to_owned();

    for _ in 0..MAX_SEGMENTS {
        let cut = cut_first_segment(&current);
        let next = cut.map(|(head, rest)| (head, without_comments(&rest).to_owned()));

        match next {
            Some((head, rest)) if !rest.is_empty() && is_setup(&head) => current = rest,
            _ if current.is_empty() => return command.to_owned(),
            _ => return current,
        }
    }

    command.to_owned()
}

pub fn is_assignment(word: &str) -> bool {
    let Some(first) = word.chars().next() else {
        return false;
    };

    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }

    let name_end = word.find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'));
    let rest = name_end.map_or("", |at| &word[at..]);

    rest.strip_prefix('+').unwrap_or(rest).starts_with('=')
}

fn is_listed(list: &[&str], word: &str) -> bool {
    list.contains(&word)
}

fn option_tables(wrapper: &str) -> (&'static [&'static str], &'static [&'static str]) {
    match wrapper {
        "env" => (&ENV_FLAGS, &ENV_VALUED),
        _ => (&SUDO_FLAGS, &SUDO_VALUED),
    }
}

fn after_options(text: &str, start: usize, wrapper: &str) -> Option<usize> {
    let (flags, valued) = option_tables(wrapper);
    let mut index = start;

    loop {
        let word = read_word(text, skip_space(text, index))?;

        if word.value.is_empty() {
            return None;
        }

        if is_listed(valued, &word.value) {
            index =
                read_word(text, skip_space(text, word.end)).map_or(text.len(), |value| value.end);
        } else if is_listed(flags, &word.value) || is_assignment(&word.value) {
            index = word.end;
        } else {
            return Some(if word.value == "--" { word.end } else { index });
        }
    }
}

/* wrapper-only commands keep their text */
pub fn without_wrappers(command: &str) -> String {
    let mut index = skip_space(command, 0);

    while let Some(word) = read_word(command, index) {
        let wrapper = matches!(word.value.as_str(), "env" | "sudo").then_some(word.value.as_str());
        let next = match wrapper {
            Some(name) => after_options(command, word.end, name),
            None if is_assignment(&word.value) => Some(word.end),
            None => break,
        };

        let Some(next) = next else {
            return command.to_owned();
        };

        index = skip_space(command, next);
    }

    let rest = &command[index..];

    if rest.is_empty() {
        command.to_owned()
    } else {
        rest.to_owned()
    }
}
