use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use futures::StreamExt;
use markhor_contract::ids::{ProjectId, WorktreeId};
use markhor_contract::worktree::Worktree;
use tokio::sync::Semaphore;

use crate::git::repo::git;
use crate::worktree::status::GIT_PARALLEL;

pub async fn unpushed_counts(
    records: &[Worktree],
    jobs: Arc<Semaphore>,
) -> HashMap<WorktreeId, Option<u32>> {
    let batch = match records.first() {
        Some(record) => crate::git::version::batch_counts_available(Path::new(&record.path))
            .await
            .unwrap_or(false),
        None => return HashMap::new(),
    };

    counts_for_version(records, jobs, batch).await
}

async fn counts_for_version(
    records: &[Worktree],
    jobs: Arc<Semaphore>,
    batch: bool,
) -> HashMap<WorktreeId, Option<u32>> {
    if !batch {
        return futures::stream::iter(records.to_vec())
            .map(|record| {
                let jobs = jobs.clone();

                async move {
                    let Ok(_permit) = jobs.acquire_owned().await else {
                        return (record.worktree_id, None);
                    };
                    let count = legacy_unpushed(&record).await.ok();

                    (record.worktree_id, count)
                }
            })
            .buffered(GIT_PARALLEL)
            .collect()
            .await;
    }

    let mut groups: HashMap<(ProjectId, String), Vec<Worktree>> = HashMap::new();

    for record in records {
        groups
            .entry((record.project_id, record.base_branch.clone()))
            .or_default()
            .push(record.clone());
    }

    let batches: Vec<_> = futures::stream::iter(groups.into_values())
        .map(|records| {
            let jobs = jobs.clone();

            async move {
                let Ok(_permit) = jobs.acquire_owned().await else {
                    return records
                        .into_iter()
                        .map(|record| (record.worktree_id, None))
                        .collect();
                };

                read_group(records).await
            }
        })
        .buffered(GIT_PARALLEL)
        .collect()
        .await;

    batches.into_iter().flatten().collect()
}

async fn legacy_unpushed(record: &Worktree) -> Result<u32, crate::git::command::ToolError> {
    let dir = Path::new(&record.path);
    let reference = format!("refs/heads/{}", record.branch);
    let upstream = git(dir, &["for-each-ref", "--format=%(upstream)", &reference]).await?;
    let against = if upstream.is_empty() {
        &record.base_branch
    } else {
        &upstream
    };
    let count = git(
        dir,
        &[
            "rev-list",
            "--count",
            &format!("{against}..{}", record.branch),
        ],
    )
    .await?;

    count
        .parse()
        .map_err(|_| crate::git::command::ToolError::Failed("invalid ahead count".into()))
}

async fn read_group(records: Vec<Worktree>) -> Vec<(WorktreeId, Option<u32>)> {
    let Some(first) = records.first() else {
        return Vec::new();
    };
    let format = format!(
        "--format=%(refname:lstrip=2)%09%(upstream)%09%(upstream:track,nobracket)%09%(ahead-behind:{})",
        first.base_branch
    );
    let output = git(
        Path::new(&first.path),
        &["for-each-ref", &format, "refs/heads/"],
    )
    .await;
    let counts: HashMap<_, _> = output
        .as_deref()
        .unwrap_or("")
        .lines()
        .filter_map(parse_count)
        .collect();

    records
        .into_iter()
        .map(|record| {
            (
                record.worktree_id,
                counts.get(record.branch.as_str()).copied().flatten(),
            )
        })
        .collect()
}

fn parse_count(line: &str) -> Option<(&str, Option<u32>)> {
    let mut fields = line.split('\t');
    let branch = fields.next()?;
    let upstream = fields.next()?;
    let tracking = fields.next()?;
    let base = fields.next()?;
    let count = if upstream.is_empty() {
        base.split_whitespace().next().and_then(|n| n.parse().ok())
    } else if tracking == "gone" {
        None
    } else {
        Some(
            tracking
                .split(", ")
                .find_map(|part| part.strip_prefix("ahead "))
                .and_then(|n| n.parse().ok())
                .unwrap_or(0),
        )
    };

    Some((branch, count))
}

#[cfg(test)]
#[path = "worktree-status-batch-tests.rs"]
mod tests;
