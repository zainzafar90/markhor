#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_adapter_fake::Barriers;
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::worktree::{WorktreeFacts, WorktreeKind};
use rusqlite::params;
use tokio::sync::{Notify, watch};

use crate::dispatch::folder_locks::FolderLocks;
use crate::store::handle::Store;
use crate::terminal::config::TerminalConfig;
use crate::terminal::registry::Terminals;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::row::insert_worktree;
use crate::worktree::size::SizeCache;

pub struct World {
    pub ctx: WorktreeCtx,
    pub chat: ConversationId,
    pub project: PathBuf,
    pub folder: PathBuf,
    pub id: WorktreeId,
    pub _dir: tempfile::TempDir,
    pub _stop: watch::Sender<bool>,
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@markhor.invalid",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let chat = ConversationId::new_v7();
    let project_id = ProjectId::new_v7();
    let id = WorktreeId::new_v7();

    std::fs::create_dir(&project).unwrap();

    let project = std::fs::canonicalize(&project).unwrap();
    let folder = project.join(".markhor-worktrees/test");

    git(&project, &["init", "-q", "-b", "main"]);
    std::fs::write(project.join("README.md"), "hello\n").unwrap();
    std::fs::write(project.join(".gitignore"), ".markhor-worktrees/\n.env\n").unwrap();
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "initial"]);
    git(
        &project,
        &[
            "worktree",
            "add",
            "-qb",
            "markhor/test",
            folder.to_str().unwrap(),
        ],
    );

    let facts = WorktreeFacts {
        worktree_id: id,
        project_id,
        kind: WorktreeKind::Folder,
        path: folder.to_str().unwrap().to_owned(),
        branch: "markhor/test".into(),
        base_branch: "main".into(),
        base_commit: git(&project, &["rev-parse", "HEAD"]),
    };
    let project_text = project.to_str().unwrap().to_owned();
    let cwd = folder.to_str().unwrap().to_owned();

    store.write(move |tx| {
        tx.execute(
            "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at)
             VALUES (?1, 'test', ?2, 'fake', '2026-10-29', '2026-10-29')",
            params![project_id.to_string(), project_text],
        )?;
        tx.execute(
            "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness, project_id)
             VALUES (?1, 'test', ?2, 'default', 'test', '2026-10-29', 'fake', ?3)",
            params![chat.to_string(), cwd, project_id.to_string()],
        )?;
        insert_worktree(tx, chat, &facts, "2026-10-29")
    }).await.unwrap();

    let (_stop, shutdown) = watch::channel(false);
    let config = TerminalConfig {
        shell: "/bin/sh".into(),
        env: Vec::new(),
        public_bind: false,
    };
    let ctx = WorktreeCtx {
        terminals: Terminals::new(store.clone(), shutdown, config),
        store,
        barriers: Barriers::new(),
        folders: FolderLocks::new(Arc::new(Notify::new())),
        sizes: SizeCache::default(),
        statuses: Default::default(),
    };

    World {
        ctx,
        chat,
        project,
        folder,
        id,
        _dir: dir,
        _stop,
    }
}
