use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use zenro_contract::ids::ProjectId;
use zenro_contract::worktree::{UntrackedWorktree, Worktree, WorktreeKind};

use crate::command::receipt::parse_uuid;
use crate::git::repo::git;
use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_text};
use crate::worktree::config::{WorktreeConfig, load_config};
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::remove::{mark_removed, prune};
use crate::worktree::row::select_worktrees;

pub const LIVE_IN_PROJECT: &str = "project_id = ?1 AND state <> 'removed'";

/* a folder this young may be a create still in flight */
const ORPHAN_GRACE: Duration = Duration::from_secs(3600);

/* gone folders become removed; strays only reported */
pub async fn reconcile_project(
    ctx: &WorktreeCtx,
    project_id: ProjectId,
    project: &Path,
) -> Result<Vec<UntrackedWorktree>, OpError> {
    let id = project_id.to_string();
    let records = ctx
        .store
        .read(move |conn| select_worktrees(conn, LIVE_IN_PROJECT, &id))
        .await?;
    let mut present = Vec::new();
    let mut gone = false;

    for record in records {
        if record.kind == WorktreeKind::Folder && !Path::new(&record.path).exists() {
            tracing::info!(worktree_id = %record.worktree_id, "worktree folder is gone; marking removed");
            mark_removed(&ctx.store, record).await?;
            gone = true;
        } else {
            present.push(record);
        }
    }

    if gone {
        prune(project).await;
    }

    let config = ctx.store.read(|conn| load_config(conn)).await?;
    let untracked = untracked_folders(project_id, project, &config, &present).await;

    Ok(untracked)
}

/* every managed root's folder for this project, default one included */
fn scan_dirs(project: &Path, project_id: ProjectId, config: &WorktreeConfig) -> Vec<PathBuf> {
    let mut dirs = vec![project.join(WORKTREES_DIR)];

    for root in config.root.iter().chain(&config.previous_roots) {
        dirs.push(root.join(project_id.to_string()));
    }

    dirs
}

fn young(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.elapsed().ok())
        .is_none_or(|age| age < ORPHAN_GRACE)
}

pub(super) async fn untracked_folders(
    project_id: ProjectId,
    project: &Path,
    config: &WorktreeConfig,
    known: &[Worktree],
) -> Vec<UntrackedWorktree> {
    let mut untracked = Vec::new();

    for dir in scan_dirs(project, project_id, config) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let Ok(path) = std::fs::canonicalize(entry.path()) else {
                continue;
            };
            let Ok(text) = path_text(&path) else {
                continue;
            };

            if !path.is_dir() || young(&path) || known.iter().any(|record| record.path == text) {
                continue;
            }

            untracked.push(UntrackedWorktree {
                project_id,
                branch: None,
                path: text,
            });
        }
    }

    untracked.sort_by(|left, right| left.path.cmp(&right.path));

    if !untracked.is_empty() {
        let branches = registered_branches(project).await;

        for record in &mut untracked {
            record.branch = branches.get(Path::new(&record.path)).cloned();
        }
    }

    untracked
}

/* one git call: path to branch */
async fn registered_branches(project: &Path) -> HashMap<PathBuf, String> {
    let Ok(text) = git(project, &["worktree", "list", "--porcelain"]).await else {
        return HashMap::new();
    };
    let mut branches = HashMap::new();
    let mut path = None;

    for line in text.lines() {
        if let Some(found) = line.strip_prefix("worktree ") {
            path = std::fs::canonicalize(found).ok();
        } else if let Some(reference) = line.strip_prefix("branch ")
            && let Some(path) = path.take()
        {
            let branch = reference.strip_prefix("refs/heads/").unwrap_or(reference);

            branches.insert(path, branch.to_owned());
        }
    }

    branches
}

/* only projects that have live records */
pub async fn reconcile_at_boot(ctx: WorktreeCtx) {
    if let Err(error) = crate::worktree::move_recover::recover_pending(&ctx).await {
        tracing::error!(%error, "boot folder move recovery failed");

        return;
    }

    let projects = ctx
        .store
        .read(|conn| {
            let mut statement = conn.prepare(
                "SELECT DISTINCT p.project_id, p.path FROM projects p
                 JOIN worktrees w ON w.project_id = p.project_id WHERE w.state <> 'removed'",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;

            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .await;
    let projects = match projects {
        Ok(projects) => projects,
        Err(error) => {
            tracing::error!(%error, "boot worktree reconcile could not read projects");

            return;
        }
    };

    for (id, path) in projects {
        let Ok(project_id) = parse_uuid(&id).map(ProjectId) else {
            continue;
        };

        if let Err(error) = reconcile_project(&ctx, project_id, Path::new(&path)).await {
            tracing::warn!(%project_id, %error, "boot worktree reconcile failed");
        }
    }
}
