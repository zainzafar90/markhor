use std::path::Path;

use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::worktree::add::AddedWorktree;

/* undo add_worktree for a call that was refused after it made the folder; best effort.
A reused folder is someone's work, and git itself refuses to drop a changed one. */
pub async fn discard_worktree(project: &Path, added: &AddedWorktree) {
    if !added.created {
        return;
    }

    let steps: [Vec<&str>; 2] = [
        vec!["worktree", "remove", &added.folder],
        vec!["branch", "-d", &added.branch],
    ];

    for args in steps {
        if let Err(error) = run_ok(Tool::Git, project, &args, PUBLISH_STEP).await {
            tracing::warn!(%error, branch = %added.branch, "refused worktree not fully removed");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use markhor_contract::ids::{ConversationId, ProjectId};

    use super::*;
    use crate::worktree::add::{AddRequest, AddedWorktree, add_worktree};
    use crate::worktree::config::WorktreeConfig;

    fn run(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .unwrap();

        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    async fn add(project: &Path, chat: ConversationId) -> AddedWorktree {
        let request = AddRequest {
            project,
            project_id: ProjectId::new_v7(),
            conversation_id: chat,
            title: None,
            base: None,
            config: &WorktreeConfig::default(),
            copy_paths: &[],
        };

        add_worktree(request).await.unwrap()
    }

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();

        run(dir.path(), &["init", "-q", "-b", "main"]);
        run(dir.path(), &["config", "user.email", "t@example.com"]);
        run(dir.path(), &["config", "user.name", "t"]);
        std::fs::write(dir.path().join("a.txt"), "a\n").unwrap();
        run(dir.path(), &["add", "-A"]);
        run(dir.path(), &["commit", "-q", "-m", "first"]);

        dir
    }

    #[tokio::test]
    async fn an_adopted_worktree_with_edits_survives_a_refused_create() {
        let project = repo();
        let chat = ConversationId::new_v7();
        let first = add(project.path(), chat).await;

        /* a crash left it; the person kept working in it */
        std::fs::write(Path::new(&first.folder).join("edit.txt"), "mine\n").unwrap();

        let adopted = add(project.path(), chat).await;

        discard_worktree(project.path(), &adopted).await;

        assert!(Path::new(&first.folder).join("edit.txt").exists());
        assert!(run(project.path(), &["branch", "--list", &first.branch]).contains("markhor/"));
    }

    #[tokio::test]
    async fn a_worktree_this_call_made_is_removed_unless_it_has_changes() {
        let project = repo();
        let clean = add(project.path(), ConversationId::new_v7()).await;
        let edited = add(project.path(), ConversationId::new_v7()).await;

        std::fs::write(Path::new(&edited.folder).join("edit.txt"), "mine\n").unwrap();
        discard_worktree(project.path(), &clean).await;
        discard_worktree(project.path(), &edited).await;

        assert!(!Path::new(&clean.folder).exists());
        assert!(run(project.path(), &["branch", "--list", &clean.branch]).is_empty());
        assert!(Path::new(&edited.folder).join("edit.txt").exists());
    }
}
