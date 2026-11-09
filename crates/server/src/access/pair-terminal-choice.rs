use std::io::{BufRead, IsTerminal, Write};

use crate::access::device_pairing::Grant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalChoice {
    Ask,
    On,
    Off,
}

/* the flags are exclusive; neither means ask */
pub fn choice_of(on: bool, off: bool) -> TerminalChoice {
    match (on, off) {
        (true, _) => TerminalChoice::On,
        (false, true) => TerminalChoice::Off,
        (false, false) => TerminalChoice::Ask,
    }
}

pub fn grant_for(
    choice: TerminalChoice,
    ask: impl FnOnce() -> Result<bool, String>,
) -> Result<Grant, String> {
    let on = match choice {
        TerminalChoice::On => true,
        TerminalChoice::Off => false,
        TerminalChoice::Ask => ask()?,
    };

    Ok(if on { Grant::Terminal } else { Grant::Nothing })
}

fn is_yes(answer: &str) -> bool {
    matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/* off unless a person is at the console */
pub fn ask_on_terminal() -> Result<bool, String> {
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Ok(false);
    }

    let mut stderr = std::io::stderr();

    write!(
        stderr,
        "Turn on the terminal for this device? It runs shell commands as you. [y/N] "
    )
    .and_then(|()| stderr.flush())
    .map_err(|error| format!("cannot ask: {error}"))?;

    let mut line = String::new();

    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|error| format!("cannot read the answer: {error}"))?;

    Ok(is_yes(&line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn never() -> Result<bool, String> {
        Err("asked".to_owned())
    }

    #[test]
    fn the_flags_decide_without_asking() {
        assert_eq!(
            grant_for(choice_of(true, false), never),
            Ok(Grant::Terminal)
        );
        assert_eq!(grant_for(choice_of(false, true), never), Ok(Grant::Nothing));
    }

    #[test]
    fn with_no_flag_the_answer_decides() {
        assert_eq!(
            grant_for(choice_of(false, false), || Ok(true)),
            Ok(Grant::Terminal)
        );
        assert_eq!(
            grant_for(TerminalChoice::Ask, || Ok(false)),
            Ok(Grant::Nothing)
        );
        assert!(grant_for(TerminalChoice::Ask, never).is_err());
    }

    #[test]
    fn only_yes_turns_it_on() {
        assert!(is_yes("y\n") && is_yes(" YES "));
        assert!(!is_yes("\n") && !is_yes("no") && !is_yes("yep"));
    }
}
