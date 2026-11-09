use std::path::Path;

use crate::op_error::OpError;
use crate::transfer::refusal::refused;

/* survives a crash; git may have written */
pub async fn begin_apply(marker: &Path) -> Result<(), OpError> {
    let file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(marker)
        .await
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => interrupted(),
            _ => OpError::Persistence(format!("apply marker: {error}")),
        })?;

    file.sync_all()
        .await
        .map_err(|error| OpError::Persistence(format!("apply marker: {error}")))
}

pub fn interrupted() -> OpError {
    refused("An earlier apply was interrupted. Start the move again")
}
