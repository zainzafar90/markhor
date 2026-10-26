use std::process::Output;
use std::time::Duration;

use tokio::process::Child;

use crate::git::command::{ToolError, kill_group};

/* timeout kills the whole process group */
pub async fn wait_bounded(
    child: Child,
    timeout: Duration,
    label: &str,
) -> Result<Output, ToolError> {
    let group = child.id();

    match tokio::time::timeout(timeout, child.wait_with_output()).await {
        Err(_) => {
            kill_group(group);

            Err(ToolError::Timeout(label.to_owned()))
        }
        Ok(Err(error)) => Err(ToolError::Failed(format!("{label}: {error}"))),
        Ok(Ok(output)) => Ok(output),
    }
}
