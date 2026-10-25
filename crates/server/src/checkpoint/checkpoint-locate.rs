use std::path::{Path, PathBuf};

use crate::checkpoint::git::Deadline;
use crate::checkpoint::git_command::discover;
use crate::checkpoint::snapshot::CaptureFail;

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

    let layout = discover(
        cwd,
        &[
            "rev-parse",
            "--show-toplevel",
            "--git-common-dir",
            "--git-path",
            "index",
        ],
        deadline,
    );
    let head = discover(cwd, &["rev-parse", "-q", "--verify", "HEAD"], deadline);
    let (layout, head) = tokio::join!(layout, head);
    let layout = layout?;

    if !layout.success {
        return Err(CaptureFail::NotGit);
    }

    let layout_text = std::str::from_utf8(&layout.stdout)
        .map_err(|error| CaptureFail::Failed(format!("git folder is not utf-8: {error}")))?;
    let lines: Vec<&str> = layout_text.lines().collect();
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
        head: head
            .success
            .then(|| String::from_utf8_lossy(&head.stdout).trim().to_owned()),
    })
}

/* rev-parse prints paths relative to where it ran */
fn absolute(cwd: &Path, printed: &str) -> PathBuf {
    cwd.join(printed)
}
