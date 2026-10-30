use std::path::Path;
use std::time::Duration;

use tokio::process::Command;

use crate::process::group_run::group_command;

const TERM_GRACE: Duration = Duration::from_secs(3);

/* '...' with any quote closed, escaped and reopened */
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/* the pipe on stdin is the parent's life: when it closes, the whole group is ended */
pub fn watched(program: &Path, args: &[&str]) -> Command {
    let words: Vec<String> = std::iter::once(program.to_string_lossy().into_owned())
        .chain(args.iter().map(|arg| (*arg).to_owned()))
        .map(|word| quoted(&word))
        .collect();
    let mut command = group_command("/bin/sh");

    command
        .arg("-c")
        .arg(include_str!("agent-cli-watch.sh"))
        .arg("markhor-watch")
        .arg(format!("exec {}", words.join(" ")))
        .arg(TERM_GRACE.as_secs().to_string())
        .stdin(std::process::Stdio::piped());

    command
}

#[cfg(test)]
#[path = "agent-cli-watch-tests.rs"]
mod tests;
