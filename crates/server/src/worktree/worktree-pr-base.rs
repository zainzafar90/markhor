use std::path::Path;

use crate::git::command::{READ_STEP, Tool, run};
use crate::git::repo::branch_exists;
use crate::op_error::OpError;

/* gh wants the branch name: origin/x becomes x; a commit base has none */
pub async fn pr_base(dir: &Path, recorded: &str) -> Result<Option<String>, OpError> {
    if branch_exists(dir, recorded).await? {
        return Ok(Some(recorded.to_owned()));
    }

    let Some((_, name)) = recorded.split_once('/') else {
        return Ok(None);
    };
    let tracking = format!("refs/remotes/{recorded}");
    let known = run(
        Tool::Git,
        dir,
        &["show-ref", "--verify", "-q", &tracking],
        READ_STEP,
    )
    .await?;

    Ok(known.success.then(|| name.to_owned()))
}
