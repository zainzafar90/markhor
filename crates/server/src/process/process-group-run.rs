use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::process::{Command as StdCommand, Stdio};

use tokio::process::Command;

/* own group, no stdin, C locale */
pub fn group_std(program: impl AsRef<OsStr>) -> StdCommand {
    let mut command = StdCommand::new(program);

    command
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .process_group(0);

    command
}

/* the group leader dies with the dropped child */
pub fn group_command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::from(group_std(program));

    command.kill_on_drop(true);

    command
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[tokio::test]
    async fn the_child_leads_its_own_group_with_a_c_locale_and_no_stdin() {
        let output = group_command("/bin/sh")
            .args(["-c", "echo $LC_ALL $$; ps -o pgid= -p $$; cat; echo end"])
            .output()
            .await
            .unwrap();
        let text = String::from_utf8_lossy(&output.stdout);
        let words: Vec<&str> = text.split_whitespace().collect();

        assert_eq!(words.len(), 4, "{text}");
        assert_eq!(words[0], "C");
        assert_eq!(words[1], words[2]);
        assert_eq!(words[3], "end");
    }
}
