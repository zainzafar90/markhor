use std::ffi::OsString;
use std::path::{Path, PathBuf};

use markhor_adapter_acp::{AcpAgentSpec, GOOGLE_METHOD};
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::antigravity::ANTIGRAVITY_ID;

const SETTINGS_CAP: u64 = 1 << 20;
const LABEL: &str = "Antigravity";
/* relative value moves with the cwd */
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

/* sign-in and chats must share settings home */
pub fn check_home(value: Option<OsString>) -> Result<(), String> {
    match value {
        Some(path) if !Path::new(&path).is_absolute() => {
            Err(format!("{HOME_VAR} must be an absolute path"))
        }
        _ => Ok(()),
    }
}

/* only auth.type is read; never a credential */
pub fn settings_auth_method(text: &str) -> Option<String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            tracing::debug!(%error, "Antigravity settings are not JSON");

            return None;
        }
    };

    value.get("auth")?.get("type")?.as_str().map(str::to_owned)
}

pub fn check_auth_method(method: Option<&str>) -> Result<(), String> {
    match method {
        None | Some(GOOGLE_METHOD) => Ok(()),
        Some(other) => Err(format!(
            "Antigravity settings use {other}, which Markhor does not support yet. Switch the settings to the Google account method and sign in again."
        )),
    }
}

/* the ACP settings file under the agent's home */
pub fn settings_path(home: Option<&OsString>, user_home: Option<OsString>) -> Option<PathBuf> {
    let base = match home {
        Some(home) => PathBuf::from(home),
        None => Path::new(&user_home?).join(".gemini"),
    };

    Some(base.join("antigravity-acp").join("settings.json"))
}

/* absent settings means the default method */
pub async fn read_auth_method(home: Option<&OsString>) -> Option<String> {
    let path = settings_path(home, std::env::var_os("HOME"))?;

    match tokio::fs::metadata(&path).await {
        Ok(meta) if meta.len() <= SETTINGS_CAP => {}
        Ok(_) => return None,
        Err(error) => {
            tracing::debug!(%error, "Antigravity settings not read");

            return None;
        }
    }

    match tokio::fs::read_to_string(&path).await {
        Ok(text) => settings_auth_method(&text),
        Err(error) => {
            tracing::warn!(%error, "Antigravity settings could not be read");

            None
        }
    }
}

#[cfg(test)]
#[path = "antigravity-spec-tests.rs"]
mod tests;
