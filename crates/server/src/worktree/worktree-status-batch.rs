use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use futures::StreamExt;
use tokio::sync::Semaphore;
use zenro_contract::ids::{ProjectId, WorktreeId};
use zenro_contract::worktree::Worktree;

use crate::git::repo::git;
use crate::worktree::status::GIT_PARALLEL;

pub async fn unpushed_counts(
    records: &[Worktree],
    jobs: Arc<Semaphore>,
) -> HashMap<WorktreeId, Option<u32>> {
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
mod tests {
    use super::{parse_count, unpushed_counts};

    use std::sync::Arc;
    use tokio::sync::Semaphore;

    use crate::worktree::move_test_world::{git, world};
    use crate::worktree::row::find_worktree;

    #[test]
    fn upstream_counts_take_precedence_over_base_and_gone_is_unknown() {
        assert_eq!(parse_count("a\t\t\t3 2"), Some(("a", Some(3))));
        assert_eq!(
            parse_count("a\torigin/a\tahead 2, behind 1\t8 4"),
            Some(("a", Some(2)))
        );
        assert_eq!(
            parse_count("a\torigin/a\tbehind 1\t8 4"),
            Some(("a", Some(0)))
        );
        assert_eq!(parse_count("a\torigin/a\tgone\t8 4"), Some(("a", None)));
    }

    #[tokio::test]
    async fn batch_counts_follow_real_branch_commits_and_missing_bases_are_unknown() {
        let world = world().await;
        let id = world.id;
        let mut record = world
            .ctx
            .store
            .read(move |conn| find_worktree(conn, id))
            .await
            .unwrap()
            .unwrap();

        git(&world.project, &["tag", "zenro/test"]);

        assert_eq!(
            unpushed_counts(&[record.clone()], Arc::new(Semaphore::new(8))).await[&id],
            Some(0)
        );

        std::fs::write(world.folder.join("feature"), "done\n").unwrap();
        git(&world.folder, &["add", "-A"]);
        git(&world.folder, &["commit", "-qm", "feature"]);

        assert_eq!(
            unpushed_counts(&[record.clone()], Arc::new(Semaphore::new(8))).await[&id],
            Some(1)
        );

        record.base_branch = "missing".into();

        assert_eq!(
            unpushed_counts(&[record], Arc::new(Semaphore::new(8))).await[&id],
            None
        );
    }
}
