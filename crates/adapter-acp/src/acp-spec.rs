use std::path::PathBuf;

use zenro_contract::acp_agent::AcpAgentId;

const LABEL_MAX: usize = 40;
const ARGS_MAX: usize = 32;
const ARG_MAX: usize = 512;
const ENV_MAX: usize = 32;

/* passed through; everything else needs the allowlist */
pub const BASE_ENV: [&str; 12] = [
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TMPDIR",
    "TERM",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
];

/* one configured ACP agent; fixed argv, no shell */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcpAgentSpec {
    pub id: AcpAgentId,
    pub label: String,
    pub command: PathBuf,
    pub args: Vec<String>,
    pub env_allow: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("ACP agent {id}: {reason}")]
pub struct SpecError {
    pub id: String,
    pub reason: String,
}

impl AcpAgentSpec {
    pub fn checked(self) -> Result<Self, SpecError> {
        let refuse = |reason: &str| {
            Err(SpecError {
                id: self.id.to_string(),
                reason: reason.to_owned(),
            })
        };

        if self.label.trim().is_empty() || self.label.chars().count() > LABEL_MAX {
            return refuse("label must be 1 to 40 characters");
        }

        if self.label.chars().any(char::is_control) {
            return refuse("label has a control character");
        }

        if !self.command.is_absolute() {
            return refuse("command must be an absolute path");
        }

        if self.args.len() > ARGS_MAX || self.args.iter().any(|arg| !valid_arg(arg)) {
            return refuse("an argument is empty, too long or has a NUL");
        }

        if self.env_allow.len() > ENV_MAX || self.env_allow.iter().any(|name| !valid_env(name)) {
            return refuse("an env name is not A-Z, 0-9 or _, or uses the ZENRO_ prefix");
        }

        Ok(self)
    }
}

fn valid_arg(arg: &str) -> bool {
    !arg.is_empty() && arg.len() <= ARG_MAX && !arg.contains('\0')
}

fn valid_env(name: &str) -> bool {
    let shaped = !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_');

    shaped && !name.starts_with("ZENRO_")
}

#[cfg(test)]
#[path = "acp-spec-tests.rs"]
mod tests;
