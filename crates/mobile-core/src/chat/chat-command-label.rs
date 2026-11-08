/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
use crate::chat::chat_command_label_prefix::{without_setup, without_wrappers};
use crate::chat::chat_command_label_unwrap::unwrap_shell;

const MAX_DEPTH: usize = 8;

fn is_control(code: u32) -> bool {
    let spacing = matches!(code, 9 | 10 | 13);

    (code < 32 && !spacing) || code == 127
}

/* escape bytes would render as invisible gaps */
fn with_visible_control_characters(text: &str) -> String {
    text.chars()
        .map(|ch| match u32::from(ch) {
            127 => '\u{2421}',
            code if is_control(code) => char::from_u32(0x2400 + code).unwrap_or(ch),
            _ => ch,
        })
        .collect()
}

fn strip(command: &str) -> String {
    let unwrapped = unwrap_shell(command).unwrap_or_else(|| command.to_owned());

    without_wrappers(&without_setup(&unwrapped))
}

/* shell wrapper, cd prefix, env and sudo removed */
pub fn command_label(command: &str) -> String {
    let mut current = command.trim().to_owned();

    for _ in 0..MAX_DEPTH {
        let next = strip(&current);

        if next == current {
            break;
        }

        current = next;
    }

    with_visible_control_characters(&current)
}

#[cfg(test)]
#[path = "chat-command-label-tests.rs"]
mod tests;
