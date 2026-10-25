use std::path::Path;

use crate::checkpoint::git::Deadline;
use crate::checkpoint::locate::locate;
use crate::checkpoint::restore_guard::unavailable;
use crate::op_error::OpError;

pub async fn validate_scope(
    root: &Path,
    saved: Option<&str>,
    deadline: Deadline,
) -> Result<(), OpError> {
    if let Some(saved) = saved {
        if root != Path::new(saved) {
            return Err(unavailable("the saved files belong to another folder"));
        }

        return Ok(());
    }

    let at = locate(root, deadline)
        .await
        .map_err(|_| unavailable("the saved folder could not be validated"))?;

    if at.toplevel != root {
        return Err(unavailable(
            "legacy snapshots inside a repository cannot be restored safely",
        ));
    }

    Ok(())
}
