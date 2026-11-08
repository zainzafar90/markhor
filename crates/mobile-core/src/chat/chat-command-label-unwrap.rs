/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */
use crate::chat::chat_command_label_words::tokenize;

const SHELLS: [&str; 7] = ["sh", "bash", "zsh", "dash", "ash", "ksh", "fish"];
const OPTIONS_WITH_VALUE: [&str; 4] = ["-o", "-O", "--rcfile", "--init-file"];
const POWERSHELL_FLAGS: [&str; 5] = ["-mta", "-nologo", "-noninteractive", "-noprofile", "-sta"];
const POWERSHELL_VALUED: [&str; 7] = [
    "-configurationname",
    "-executionpolicy",
    "-inputformat",
    "-outputformat",
    "-version",
    "-windowstyle",
    "-workingdirectory",
];

fn program_of(token: &str) -> &str {
    let name = token.rsplit(['\\', '/']).next().unwrap_or_default();
    let stem = name.len().checked_sub(4).and_then(|at| name.get(at..));

    match stem {
        Some(tail) if tail.eq_ignore_ascii_case(".exe") => &name[..name.len() - 4],
        _ => name,
    }
}

fn is_command_cluster(option: &str) -> bool {
    let Some(letters) = option.strip_prefix('-') else {
        return false;
    };

    letters.chars().all(|ch| ch.is_ascii_alphabetic()) && letters.contains('c')
}

/* later words would be script arguments */
fn shell_script(tokens: &[String]) -> Option<&str> {
    let mut index = 1;

    while index < tokens.len() {
        let option = tokens[index].as_str();

        if option == "--" || !option.starts_with('-') {
            return None;
        }

        if OPTIONS_WITH_VALUE.contains(&option) {
            index += 1;
        } else if option == "--command" || is_command_cluster(option) {
            return (index + 2 == tokens.len()).then(|| tokens[index + 1].as_str());
        }

        index += 1;
    }

    None
}

/* powershell joins every word after -Command */
fn powershell_script(tokens: &[String]) -> Option<String> {
    let mut index = 1;

    while index < tokens.len() {
        let option = tokens[index].to_lowercase();

        if POWERSHELL_VALUED.contains(&option.as_str()) {
            index += 1;
        } else if option == "-c" || option == "-command" {
            return Some(tokens[index + 1..].join(" "));
        } else if !POWERSHELL_FLAGS.contains(&option.as_str()) {
            return None;
        }

        index += 1;
    }

    None
}

fn script_of(tokens: &[String]) -> Option<String> {
    let program = program_of(tokens.first()?);

    if SHELLS.contains(&program) {
        return shell_script(tokens).map(str::to_owned);
    }

    matches!(program.to_lowercase().as_str(), "powershell" | "pwsh")
        .then(|| powershell_script(tokens))
        .flatten()
}

/* None: not a shell launch */
pub fn unwrap_shell(command: &str) -> Option<String> {
    let tokens = tokenize(command)?;
    let script = script_of(&tokens)?;
    let script = script.trim();

    (!script.is_empty()).then(|| script.to_owned())
}
