use std::path::Path;

use crate::git::command::{READ_STEP, Tool, run};
use crate::git::repo::branch_exists;
use crate::op_error::OpError;

/* gh wants the branch name: origin/x becomes x; a commit base has none */
pub async fn pr_base(dir: &Path, recorded: &str) -> Result<String, OpError> {
    if branch_exists(dir, recorded).await? {
        return Ok(recorded.to_owned());
    }

    let Some((_, name)) = recorded.split_once('/') else {
        return Err(unavailable_base(recorded));
    };
    let tracking = format!("refs/remotes/{recorded}");
    let known = run(
        Tool::Git,
        dir,
        &["show-ref", "--verify", "-q", &tracking],
        READ_STEP,
    )
    .await?;

    if !known.success {
        return Err(unavailable_base(recorded));
    }

    Ok(name.to_owned())
}

fn unavailable_base(recorded: &str) -> OpError {
    OpError::invalid(format!(
        "recorded base branch {recorded:.60} is unavailable; restore it before opening a pull request"
    ))
}
