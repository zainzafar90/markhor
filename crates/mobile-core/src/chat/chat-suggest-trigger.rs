use crate::chat::chat_suggest_code::in_code;
use crate::ffi::ffi_records_suggest::{ComposerTrigger, TriggerKind};

const MENTION_LOOKBACK: usize = 256;

fn name_ok(text: &[char]) -> bool {
    text.iter()
        .all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '.' | '-'))
}

fn utf16(text: &[char]) -> u32 {
    u32::try_from(text.iter().map(|c| c.len_utf16()).sum::<usize>()).unwrap_or(u32::MAX)
}

fn trigger(
    chars: &[char],
    kind: TriggerKind,
    span: (usize, usize),
    query: &[char],
) -> ComposerTrigger {
    let (start, end) = span;

    ComposerTrigger {
        kind,
        query: query.iter().collect(),
        start: utf16(&chars[..start]),
        end: utf16(&chars[..end]),
        at_start: chars[..start].iter().all(|c| c.is_whitespace()),
    }
}

fn slash_at(chars: &[char], caret: usize) -> Option<ComposerTrigger> {
    let mut start = caret;

    while start > 0 && !chars[start - 1].is_whitespace() {
        start -= 1;
    }

    /* caret at or before the slash: nothing typed yet */
    if start >= caret || chars[start] != '/' || !name_ok(&chars[start + 1..caret]) {
        return None;
    }

    let rest = chars[caret..]
        .iter()
        .take_while(|c| !c.is_whitespace())
        .count();

    /* "/usr|/bin": a later slash makes it a path */
    if chars[caret..caret + rest].contains(&'/') {
        return None;
    }

    let span = (start, caret + rest);

    Some(trigger(
        chars,
        TriggerKind::Slash,
        span,
        &chars[start + 1..caret],
    ))
}

fn mention_at(chars: &[char], caret: usize) -> Option<ComposerTrigger> {
    let lowest = caret.saturating_sub(MENTION_LOOKBACK);

    for at in (lowest..caret).rev() {
        match chars[at] {
            '\n' => return None,
            '@' => return mention_from(chars, caret, at),
            _ => {}
        }
    }

    None
}

fn mention_from(chars: &[char], caret: usize, at: usize) -> Option<ComposerTrigger> {
    /* "(@src" counts; "me@host" does not */
    if at > 0 && !chars[at - 1].is_whitespace() && !"([{>".contains(chars[at - 1]) {
        return None;
    }

    let quoted = chars.get(at + 1) == Some(&'"');
    let from = at + if quoted { 2 } else { 1 };
    let query = &chars[from.min(caret)..caret];

    if (quoted && query.contains(&'"'))
        || (!quoted && query.first().is_some_and(|c| c.is_whitespace()))
    {
        return None;
    }

    let tail = &chars[caret..];
    let rest = if quoted {
        let run = tail
            .iter()
            .take_while(|c| **c != '"' && **c != '\n')
            .count();

        run + usize::from(tail.get(run) == Some(&'"'))
    } else {
        tail.iter()
            .take_while(|c| !c.is_whitespace() && **c != '@')
            .count()
    };
    let found = trigger(chars, TriggerKind::Mention, (at, caret + rest), query);

    Some(ComposerTrigger {
        at_start: false,
        ..found
    })
}

/* caret counts UTF-16 units; none while composing */
pub fn find_trigger(text: &str, caret_utf16: u32, composing: bool) -> Option<ComposerTrigger> {
    let chars: Vec<char> = text.chars().collect();
    let mut units = 0u32;
    let mut caret = 0;

    for c in &chars {
        if units >= caret_utf16 {
            break;
        }

        units += u32::try_from(c.len_utf16()).unwrap_or(1);
        caret += 1;
    }

    if composing || in_code(&chars[..caret].iter().collect::<String>()) {
        return None;
    }

    slash_at(&chars, caret).or_else(|| mention_at(&chars, caret))
}

#[cfg(test)]
#[path = "chat-suggest-trigger-tests.rs"]
mod tests;
