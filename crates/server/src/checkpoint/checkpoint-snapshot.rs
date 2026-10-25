use std::path::{Path, PathBuf};

use zenro_contract::ids::ConversationId;

use crate::checkpoint::git::{Deadline, GitEnv, GitOut};
use crate::checkpoint::locate::{Located, locate};
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::untracked::{Skipped, Unit, UntrackedPlan, plan_untracked, size_on_disk};
use crate::checkpoint::untracked_list::gather;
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
    pub cwd: String,
    pub tree: String,
    pub head: Option<String>,
    pub skipped: Vec<Skipped>,
    pub skipped_total: u64,
}

struct Refreshed {
    units: Result<Vec<Unit>, ToolError>,
    updated: Result<GitOut, ToolError>,
}

/* tracked files by stat, plus untracked ones inside the budgets */
pub async fn capture(
    store: &ProjectStore,
    chat: ConversationId,
    cwd: &Path,
    deadline: Deadline,
) -> Result<Taken, CaptureFail> {
    let at = locate(cwd, deadline).await?;
    let (index, borrowed) = prepare(store, chat, &at).await?;
    let env = GitEnv::new(store.dir(), &at.toplevel, &index);
    let mut round = refresh(&env, deadline).await;

    /* a split index points at files only the checkout has */
    if borrowed && broke(&round.updated) {
        reseed(&env, &index, &at, deadline).await?;
        round = refresh(&env, deadline).await;
    }

    let updated = round.updated?;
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

    let plan = untracked_plan(&at.toplevel, round.units?).await?;

    if !plan.accepted.is_empty() {
        let input = plan.accepted.join("\0").into_bytes();
        let args = ["update-index", "--add", "--remove", "-z", "--stdin"];

        env.ok(&args, Some(input), deadline).await?;
    }

    let tree = env.ok(&["write-tree"], None, deadline).await?;

    let taken = Taken {
        cwd: cwd
            .to_str()
            .ok_or_else(|| CaptureFail::Failed("checkpoint folder is not utf-8".to_owned()))?
            .to_owned(),
        tree: tree_id(&tree)?,
        head: at.head,
        skipped: plan.skipped,
        skipped_total: plan.skipped_total + unreadable as u64,
    };

    crate::checkpoint::snapshot_scope::scope(&env, &at.toplevel, cwd, taken, deadline).await
}

/* both walk the folder, so they run side by side */
async fn refresh(env: &GitEnv, deadline: Deadline) -> Refreshed {
    let (units, updated) = tokio::join!(
        gather(env, deadline),
        env.run(&["add", "-u", "--ignore-errors"], None, deadline),
    );

    Refreshed { units, updated }
}

fn broke(updated: &Result<GitOut, ToolError>) -> bool {
    updated
        .as_ref()
        .is_ok_and(|out| !out.success && out.stderr.starts_with("fatal:"))
}

/* the checkout's own index could not be borrowed; start from HEAD */
async fn reseed(
    env: &GitEnv,
    index: &Path,
    at: &Located,
    deadline: Deadline,
) -> Result<(), CaptureFail> {
    std::fs::remove_file(index)
        .map_err(|error| CaptureFail::Failed(format!("index reset: {error}")))?;

    let args: &[&str] = if at.head.is_some() {
        &["read-tree", "HEAD"]
    } else {
        &["read-tree", "--empty"]
    };

    env.ok(args, None, deadline).await?;

    Ok(())
}

async fn untracked_plan(root: &Path, units: Vec<Unit>) -> Result<UntrackedPlan, CaptureFail> {
    let root = root.to_path_buf();

    tokio::task::spawn_blocking(move || plan_untracked(units, &|path| size_on_disk(&root, path)))
        .await
        .map_err(|error| CaptureFail::Failed(format!("untracked scan failed: {error}")))
}

/* store files, and the chat's index; true when it was just borrowed */
async fn prepare(
    store: &ProjectStore,
    chat: ConversationId,
    at: &Located,
) -> Result<(PathBuf, bool), CaptureFail> {
    let (store, at) = (store.clone(), at.clone());
    let index = store.index_of(chat);
    let seeded = index.clone();

    let borrowed = tokio::task::spawn_blocking(move || {
        store.prepare(
            &at.common_dir.join("objects"),
            &at.common_dir.join("info/exclude"),
        )?;

        if seeded.exists() || !at.user_index.is_file() {
            return Ok::<bool, std::io::Error>(false);
        }

        let part = seeded.with_extension("part");

        std::fs::copy(&at.user_index, &part)?;
        std::fs::rename(&part, &seeded)?;

        Ok(true)
    })
    .await
    .map_err(|error| CaptureFail::Failed(format!("store setup failed: {error}")))?
    .map_err(|error| CaptureFail::Failed(format!("store setup failed: {error}")))?;

    Ok((index, borrowed))
}

fn tree_id(out: &[u8]) -> Result<String, CaptureFail> {
    let text = String::from_utf8_lossy(out).trim().to_owned();

    if text.len() < 40 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CaptureFail::Failed(format!("write-tree printed {text:?}")));
    }

    Ok(text)
}
