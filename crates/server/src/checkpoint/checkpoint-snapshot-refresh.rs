use crate::checkpoint::git::{Deadline, GitEnv, GitOut};
use crate::checkpoint::snapshot_scope::limit;
use crate::checkpoint::untracked::Unit;
use crate::checkpoint::untracked_list::gather;
use crate::git::command::ToolError;

pub struct Refreshed {
    pub units: Result<Vec<Unit>, ToolError>,
    pub updated: Result<GitOut, ToolError>,
}

/* both walk the folder; run them together */
pub async fn refresh(
    env: &GitEnv,
    prefix: Option<&str>,
    rehash: &[&str],
    deadline: Deadline,
) -> Refreshed {
    let mut add = vec!["--literal-pathspecs", "add", "-u", "--ignore-errors"];

    add.extend(rehash);

    add.extend(limit(prefix));

    let (units, updated) =
        tokio::join!(gather(env, prefix, deadline), env.run(&add, None, deadline),);

    Refreshed { units, updated }
}

pub fn broke(updated: &Result<GitOut, ToolError>) -> bool {
    updated
        .as_ref()
        .is_ok_and(|out| !out.success && out.stderr.starts_with("fatal:"))
}
