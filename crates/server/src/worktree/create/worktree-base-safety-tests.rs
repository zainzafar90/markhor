#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use markhor_contract::git_status::PrSummary;
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::worktree::{Worktree, WorktreeKind, WorktreeState};

use crate::git::chat::Chat;
use crate::git::pr::base_branch;
use crate::worktree::base::resolve_base;
use crate::worktree::pr_base::pr_base;
use crate::worktree::row::find_worktree;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn repository(root: &Path) -> PathBuf {
    let repo = root.join("repo");

    std::fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "Markhor Test"]);
    git(&repo, &["config", "user.email", "test@markhor.invalid"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "initial"]);
    git(&repo, &["branch", "feature"]);
    git(&repo, &["checkout", "-q", "-b", "stale-tip"]);

    git(
        &repo,
        &["commit", "-q", "--allow-empty", "-m", "tracking tip"],
    );

    git(
        &repo,
        &["update-ref", "refs/remotes/origin/feature", "HEAD"],
    );

    git(&repo, &["checkout", "-q", "main"]);

    git(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            root.join("missing.git").to_str().unwrap(),
        ],
    );

    repo
}

#[tokio::test]
async fn a_failed_remote_fetch_uses_the_verified_local_branch() {
    let root = tempfile::tempdir().unwrap();
    let repo = repository(root.path());
    let local = git(&repo, &["rev-parse", "feature"]);
    let stale = git(&repo, &["rev-parse", "origin/feature"]);
    let base = resolve_base(&repo, Some("origin/feature")).await.unwrap();

    assert_ne!(local, stale);
    assert_eq!(base.commit, local);
    assert_eq!(base.name, "feature");
}

#[tokio::test]
async fn a_failed_remote_fetch_without_a_local_branch_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let repo = repository(root.path());

    git(&repo, &["branch", "-D", "feature"]);

    let result = resolve_base(&repo, Some("origin/feature")).await;

    assert!(result.is_err(), "a stale tracking ref is never a fallback");
}

#[tokio::test]
async fn a_missing_recorded_pr_base_never_falls_back_to_main() {
    let root = tempfile::tempdir().unwrap();
    let repo = repository(root.path());

    let chat = Chat {
        id: ConversationId::new_v7(),
        title: "feature".to_owned(),
        project: repo.clone(),
        project_id: ProjectId::new_v7(),
        worktree: Some(Worktree {
            worktree_id: WorktreeId::new_v7(),
            project_id: ProjectId::new_v7(),
            conversation_id: ConversationId::new_v7(),
            kind: WorktreeKind::Folder,
            path: repo.to_string_lossy().into_owned(),
            branch: "feature".to_owned(),
            base_branch: "unavailable".to_owned(),
            base_commit: git(&repo, &["rev-parse", "main"]),
            state: WorktreeState::Active,
            pr_url: None,
            pr_number: None,
            created_at: "2026-10-29T00:00:00Z".to_owned(),
        }),
    };

    assert!(pr_base(&repo, "unavailable").await.is_err());
    assert!(base_branch(&chat, &repo, Some("origin")).await.is_err());
}

#[tokio::test]
async fn standalone_pr_facts_are_persisted_and_retries_emit_no_duplicate() {
    let world = super::move_test_world::world().await;
    let id = world.id;
    let store = &world.ctx.store;

    for number in [7, 7, 8] {
        let worktree = store
            .read(move |conn| find_worktree(conn, id))
            .await
            .unwrap()
            .unwrap();

        let pr = PrSummary {
            number,
            url: format!("https://github.com/zain/site/pull/{number}"),
            state: None,
            checks: None,
            head: None,
        };

        crate::git::publish_record::record_open_pr(store, Some(&worktree), &world.folder, &pr)
            .await
            .unwrap();
    }

    let recorded = store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    let count: i64 = store
        .read(|conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM journal WHERE type = 'worktree.published'",
                [],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();

    assert_eq!(recorded.pr_number, Some(8));

    assert_eq!(
        recorded.pr_url.as_deref(),
        Some("https://github.com/zain/site/pull/8")
    );

    assert_eq!(count, 2);
}
