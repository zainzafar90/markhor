use std::path::Path;

use markhor_contract::account::config_env_var;
use markhor_contract::harness::Harness;

use crate::agent_cli::spec::spec_of;

/* single quotes hold every character but the quote itself */
pub fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/* typed into a terminal, never run by the server */
pub fn login_command(harness: Harness, folder: &Path) -> Option<String> {
    let var = config_env_var(harness)?;
    let spec = spec_of(harness)?;

    Some(format!(
        "{var}={} {}",
        shell_quote(&folder.display().to_string()),
        spec.login_command
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_sets_one_variable_to_the_quoted_folder_before_the_cli_login() {
        let claude = login_command(Harness::Claude, Path::new("/data/accounts/claude/1")).unwrap();
        let codex = login_command(Harness::Codex, Path::new("/data/c")).unwrap();

        assert_eq!(
            claude,
            "CLAUDE_CONFIG_DIR='/data/accounts/claude/1' claude auth login"
        );
        assert_eq!(codex, "CODEX_HOME='/data/c' codex login --device-auth");
    }

    #[test]
    fn a_folder_with_quotes_spaces_or_shell_syntax_stays_one_word() {
        let command = login_command(Harness::Pi, Path::new("/a b/it's$(x);y")).unwrap();

        assert_eq!(command, "PI_CODING_AGENT_DIR='/a b/it'\\''s$(x);y' pi");
    }

    #[test]
    fn an_agent_without_a_config_variable_has_no_login_line() {
        assert_eq!(login_command(Harness::Opencode, Path::new("/x")), None);
        assert_eq!(login_command(Harness::Fake, Path::new("/x")), None);
    }
}
