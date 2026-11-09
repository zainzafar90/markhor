use std::path::Path;

use markhor_contract::ids::TransferId;
use markhor_contract::transfer_inbox::{InboxState, InboxStatus, StagedFile};

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::files::parse_file_name;
use crate::transfer::inbox::status_of;
use crate::transfer::source_lock::transfer_dir;

/* only names a move can write */
async fn list_staged(dir: &Path) -> Result<Vec<StagedFile>, OpError> {
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(OpError::Persistence(format!("staged files: {error}"))),
    };
    let mut found = Vec::new();

    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| OpError::Persistence(format!("staged files: {error}")))?
    {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };

        if parse_file_name(&name).is_err() {
            continue;
        }

        let size = entry
            .metadata()
            .await
            .map_err(|error| OpError::Persistence(format!("staged files: {error}")))?
            .len();

        found.push(StagedFile { name, size });
    }

    found.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(found)
}

/* sizes only while staged; hub skips them */
pub async fn inbox_status(app: &App, tid: TransferId) -> Result<InboxStatus, OpError> {
    let env = app.environment_id();
    let mut status = app
        .store
        .read(move |conn| status_of(conn, env, tid))
        .await?;

    if status.state == InboxState::Staged {
        let dir = transfer_dir(&app.data_dir, tid).join("in");

        status.staged_files = list_staged(&dir).await?;
    }

    Ok(status)
}

#[cfg(test)]
#[path = "transfer-inbox-files-tests.rs"]
mod tests;
