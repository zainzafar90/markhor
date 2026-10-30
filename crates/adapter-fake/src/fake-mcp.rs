use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use markhor_contract::adapter::{AdapterError, TurnRequest};

/* a bench has no agent process to read the token from, so the fake leaves it here */
pub const MCP_DIR_ENV: &str = "MARKHOR_FAKE_MCP_DIR";

pub fn leave_attach(request: &TurnRequest) -> Result<(), AdapterError> {
    let (Some(dir), Some(attach)) = (
        markhor_contract::env_names::var_os(MCP_DIR_ENV),
        &request.spawn.mcp,
    ) else {
        return Ok(());
    };
    let path = Path::new(&dir).join(format!("{}.json", request.conversation_id));
    let text = format!("{}\n{}\n", attach.url, attach.token.reveal());
    let failed = |error: std::io::Error| {
        AdapterError::Spawn(format!("fake agent could not leave its tool file: {error}"))
    };

    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(failed)
}
