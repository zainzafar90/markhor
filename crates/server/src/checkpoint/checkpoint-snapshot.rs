use std::path::{Path, PathBuf};

use zenro_contract::ids::ConversationId;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::locate::{Located, locate};
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::untracked::{Skipped, UntrackedPlan, plan_untracked, size_on_disk};
use crate::git::command::ToolError;

/* why a capture saved nothing */
#[derive(Debug)]
pub enum CaptureFail {
    NotGit,
    TimedOut,
    Failed(String),
}

impl From<ToolError> for CaptureFail {
    fn from(error: ToolError) -> Self {
        match error {
            ToolError::Timeout(_) => Self::TimedOut,
            other => Self::Failed(other.to_string()),
        }
    }
}

#[derive(Debug)]
pub struct Taken {
    pub tree: String,
    pub head: Option<String>,
    pub skipped: Vec<Skipped>,
    pub skipped_total: u64,
}

/* tracked files by stat, plus untracked ones inside the budgets */
pub async fn capture(
    store: &ProjectStore,
    chat: ConversationId,
    cwd: &Path,
    deadline: Deadline,
) -> Result<Taken, CaptureFail> {
    let at = locate(cwd, deadline).await?;
    let index = prepare(store, chat, &at).await?;
    let env = GitEnv::new(store.dir(), &at.toplevel, &index);
    let (listing, updated) = tokio::join!(
        env.ok(
            &["ls-files", "-o", "--exclude-standard", "-z"],
            None,
            deadline
        ),
        env.run(&["add", "-u", "--ignore-errors"], None, deadline),
    );
    let updated = updated?;
    let mut unreadable = 0;

    if !updated.success {
        if updated.stderr.starts_with("fatal:") {
            return Err(CaptureFail::Failed(updated.stderr));
        }

        unreadable = updated
            .stderr
            .lines()
            .filter(|line| line.starts_with("error:"))
            .count();
    }

    let plan = untracked_plan(&at.toplevel, listing?).await?;

    if !plan.accepted.is_empty() {
        let input = plan.accepted.join("\0").into_bytes();

        env.ok(
            &["update-index", "--add", "--remove", "-z", "--stdin"],
            Some(input),
            deadline,
        )
        .await?;
    }

    let tree = env.ok(&["write-tree"], None, deadline).await?;
    Ok(Taken {
        tree: tree_id(&tree)?,
        head: at.head,
        skipped: plan.skipped,
        skipped_total: plan.skipped_total + unreadable as u64,
    })
}

async fn untracked_plan(root: &Path, listing: Vec<u8>) -> Result<UntrackedPlan, CaptureFail> {
    let root = root.to_path_buf();

    tokio::task::spawn_blocking(move || {
        let entries = listing
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(<[u8]>::to_vec)
            .collect();

        plan_untracked(entries, |path| size_on_disk(&root, path))
    })
    .await
    .map_err(|error| CaptureFail::Failed(format!("untracked scan failed: {error}")))
}

/* store files, and the chat's index seeded from the checkout's */
async fn prepare(
    store: &ProjectStore,
    chat: ConversationId,
    at: &Located,
) -> Result<PathBuf, CaptureFail> {
    let (store, at) = (store.clone(), at.clone());
    let index = store.index_of(chat);
    let seeded = index.clone();

    tokio::task::spawn_blocking(move || {
        store.prepare(
            &at.common_dir.join("objects"),
            &at.common_dir.join("info/exclude"),
        )?;

        if !seeded.exists() && at.user_index.is_file() {
            let part = seeded.with_extension("part");

            std::fs::copy(&at.user_index, &part)?;
            std::fs::rename(&part, &seeded)?;
        }

        Ok::<(), std::io::Error>(())
    })
    .await
    .map_err(|error| CaptureFail::Failed(format!("store setup failed: {error}")))?
    .map_err(|error| CaptureFail::Failed(format!("store setup failed: {error}")))?;

    Ok(index)
}

fn tree_id(out: &[u8]) -> Result<String, CaptureFail> {
    let text = String::from_utf8_lossy(out).trim().to_owned();

    if text.len() < 40 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CaptureFail::Failed(format!("write-tree printed {text:?}")));
    }

    Ok(text)
}
