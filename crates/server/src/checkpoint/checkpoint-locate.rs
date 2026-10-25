use std::path::{Path, PathBuf};

use crate::checkpoint::git::Deadline;
use crate::checkpoint::snapshot::CaptureFail;
use crate::git::command::{Tool, run};

/* where the checkout keeps its work tree, objects and index */
#[derive(Debug, Clone)]
pub struct Located {
    pub toplevel: PathBuf,
    pub common_dir: PathBuf,
    pub user_index: PathBuf,
    pub head: Option<String>,
}

pub async fn locate(cwd: &Path, deadline: Deadline) -> Result<Located, CaptureFail> {
    if !cwd.is_dir() {
        return Err(CaptureFail::Failed(format!("{} is gone", cwd.display())));
    }

    let left = deadline.left("rev-parse")?;
    let layout = run(
        Tool::Git,
        cwd,
        &[
            "rev-parse",
            "--show-toplevel",
            "--git-common-dir",
            "--git-path",
            "index",
        ],
        left,
    );
    let head = run(
        Tool::Git,
        cwd,
        &["rev-parse", "-q", "--verify", "HEAD"],
        left,
    );
    let (layout, head) = tokio::join!(layout, head);
    let layout = layout?;

    if !layout.success {
        return Err(CaptureFail::NotGit);
    }

    let lines: Vec<&str> = layout.stdout.lines().collect();
    let [toplevel, common, index] = lines.as_slice() else {
        return Err(CaptureFail::Failed(format!(
            "rev-parse printed {} lines, expected 3",
            lines.len()
        )));
    };
    let head = head?;

    Ok(Located {
        toplevel: PathBuf::from(toplevel),
        common_dir: absolute(cwd, common),
        user_index: absolute(cwd, index),
        head: head.success.then(|| head.stdout.trim().to_owned()),
    })
}

/* rev-parse prints paths relative to where it ran */
fn absolute(cwd: &Path, printed: &str) -> PathBuf {
    cwd.join(printed)
}
