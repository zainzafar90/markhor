use std::ffi::OsString;
use std::path::{Path, PathBuf};

use markhor_adapter_acp::AcpAgentSpec;
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::antigravity::ANTIGRAVITY_ID;

const LABEL: &str = "Antigravity";
/* the agent's settings folder; a relative value moves with the cwd */
pub const HOME_VAR: &str = "GEMINI_HOME";

/* the launch line for the managed install */
pub fn managed_spec(entry: PathBuf, args: Vec<String>) -> Result<AcpAgentSpec, String> {
    let id = AcpAgentId::parse(ANTIGRAVITY_ID).map_err(|error| error.to_string())?;

    AcpAgentSpec {
        id,
        label: LABEL.to_owned(),
        command: entry,
        args,
        env_allow: vec![HOME_VAR.to_owned()],
    }
    .checked()
    .map_err(|error| error.to_string())
}

/* sign-in and chats must agree on where settings live */
pub fn check_home(value: Option<OsString>) -> Result<(), String> {
    match value {
        Some(path) if !Path::new(&path).is_absolute() => {
            Err(format!("{HOME_VAR} must be an absolute path"))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "antigravity-spec-tests.rs"]
mod tests;
