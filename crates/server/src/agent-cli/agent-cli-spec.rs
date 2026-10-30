use markhor_contract::agent_version::AgentVersion;
use markhor_contract::harness::Harness;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusReader {
    ClaudeJson,
    CodexText,
    CursorText,
    OpenCodeList,
    PiProvider,
}

/* fixed commands: no shell, no user text */
pub struct CliSpec {
    pub harness: Harness,
    pub name: &'static str,
    pub binary: &'static str,
    /* another install name; tried after `binary` */
    pub alt_binary: Option<&'static str>,
    pub bin_env: &'static str,
    pub minimum: AgentVersion,
    pub upgrade_hint: &'static str,
    pub status_args: &'static [&'static str],
    pub status_reader: StatusReader,
    pub update_args: &'static [&'static str],
    pub login_command: &'static str,
    pub signed_out_fix: &'static str,
    pub install_command: &'static str,
}

pub const PI_PROVIDERS: [&str; 5] = [
    "anthropic",
    "openai-codex",
    "openai",
    "google",
    "github-copilot",
];

pub const MANAGED: [CliSpec; 5] = [
    CliSpec {
        harness: Harness::Claude,
        name: "Claude Code",
        binary: "claude",
        alt_binary: None,
        bin_env: markhor_adapter_claude::BINARY_ENV,
        minimum: markhor_adapter_claude::MINIMUM_VERSION,
        upgrade_hint: markhor_adapter_claude::UPGRADE_HINT,
        status_args: &["auth", "status", "--json"],
        status_reader: StatusReader::ClaudeJson,
        update_args: &["update"],
        login_command: "claude auth login",
        signed_out_fix: "Sign in with claude auth login.",
        install_command: "curl -fsSL https://claude.ai/install.sh | bash",
    },
    CliSpec {
        harness: Harness::Codex,
        name: "Codex",
        binary: "codex",
        alt_binary: None,
        bin_env: markhor_adapter_codex::BINARY_ENV,
        minimum: markhor_adapter_codex::MINIMUM_VERSION,
        upgrade_hint: markhor_adapter_codex::UPGRADE_HINT,
        status_args: &["login", "status"],
        status_reader: StatusReader::CodexText,
        update_args: &["update"],
        login_command: "codex login --device-auth",
        signed_out_fix: "Sign in with codex login --device-auth.",
        install_command: "npm install -g @openai/codex",
    },
    CliSpec {
        harness: Harness::Opencode,
        name: "OpenCode",
        binary: "opencode",
        alt_binary: None,
        bin_env: markhor_adapter_opencode::BINARY_ENV,
        minimum: markhor_adapter_opencode::MINIMUM_VERSION,
        upgrade_hint: markhor_adapter_opencode::UPGRADE_HINT,
        status_args: &["auth", "list"],
        status_reader: StatusReader::OpenCodeList,
        update_args: &["upgrade"],
        login_command: "opencode auth login",
        signed_out_fix: "Sign in with opencode auth login.",
        install_command: "curl -fsSL https://opencode.ai/install | bash",
    },
    CliSpec {
        harness: Harness::Pi,
        name: "pi",
        binary: "pi",
        alt_binary: None,
        bin_env: markhor_adapter_pi::BINARY_ENV,
        minimum: markhor_adapter_pi::MINIMUM_VERSION,
        upgrade_hint: markhor_adapter_pi::UPGRADE_HINT,
        status_args: &["auth", "check", "--json", "--no-refresh", "--provider"],
        status_reader: StatusReader::PiProvider,
        update_args: &["update", "--self"],
        login_command: "pi",
        signed_out_fix: "Start pi and run /login.",
        install_command: markhor_adapter_pi::UPGRADE_HINT,
    },
    CliSpec {
        harness: Harness::Cursor,
        name: "Cursor",
        binary: "cursor-agent",
        alt_binary: Some("agent"),
        bin_env: markhor_adapter_cursor::BINARY_ENV,
        minimum: markhor_adapter_cursor::MINIMUM_VERSION,
        upgrade_hint: markhor_adapter_cursor::UPGRADE_HINT,
        status_args: &["status"],
        status_reader: StatusReader::CursorText,
        update_args: &["update"],
        login_command: "cursor-agent login",
        signed_out_fix: "Sign in with cursor-agent login.",
        install_command: "curl https://cursor.com/install -fsS | bash",
    },
];

pub fn spec_of(harness: Harness) -> Option<&'static CliSpec> {
    MANAGED.iter().find(|spec| spec.harness == harness)
}

impl CliSpec {
    pub fn update_command(&self) -> String {
        std::iter::once(self.binary)
            .chain(self.update_args.iter().copied())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_agents_have_a_fixed_updater_line_each() {
        let lines: Vec<String> = MANAGED.iter().map(CliSpec::update_command).collect();

        assert_eq!(
            lines,
            [
                "claude update",
                "codex update",
                "opencode upgrade",
                "pi update --self",
                "cursor-agent update"
            ]
        );
    }

    #[test]
    fn no_status_command_prints_stored_secrets() {
        for spec in &MANAGED {
            let joined = spec.status_args.join(" ");

            for banned in [
                "export",
                "print-api-key",
                "print-bearer-token",
                "--credentials",
            ] {
                assert!(!joined.contains(banned), "{} runs {banned}", spec.binary);
            }
        }
    }

    #[test]
    fn fake_has_no_spec() {
        assert!(spec_of(Harness::Fake).is_none());
    }
}
