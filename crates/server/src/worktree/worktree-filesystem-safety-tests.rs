#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::worktree::config::WorktreeConfig;
use crate::worktree::env_copy::copy_env_files;
use crate::worktree::root::{is_managed, managed_roots};

fn folders() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    let folder = dir.path().join("worktree");

    std::fs::create_dir_all(&project).unwrap();
    std::fs::create_dir_all(&folder).unwrap();

    let project = std::fs::canonicalize(project).unwrap();
    let folder = std::fs::canonicalize(folder).unwrap();

    (dir, project, folder)
}

#[test]
fn env_copy_refuses_destination_parent_and_dangling_file_symlinks() {
    let (dir, project, folder) = folders();
    let outside = dir.path().join("outside");

    std::fs::create_dir_all(project.join("config")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(project.join("config/.env"), "SECRET=1").unwrap();
    std::fs::write(project.join(".env"), "SECRET=2").unwrap();
    std::os::unix::fs::symlink(&outside, folder.join("config")).unwrap();
    std::os::unix::fs::symlink(outside.join("secret"), folder.join(".env")).unwrap();

    let report = copy_env_files(&project, &folder, &["config/.env".into(), ".env".into()]);

    assert!(report.copied.is_empty());
    assert_eq!(report.skipped.len(), 2);
    assert!(!outside.join(".env").exists());
    assert!(!outside.join("secret").exists());
}

#[test]
fn env_copy_caps_expanded_files_and_total_bytes() {
    let (_dir, project, folder) = folders();

    for index in 0..60 {
        std::fs::write(
            project.join(format!(".env{index:02}")),
            vec![0; 1024 * 1024],
        )
        .unwrap();
    }

    let report = copy_env_files(&project, &folder, &[".env*".into()]);
    let copied_bytes: u64 = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap().len())
        .sum();

    assert!(report.copied.len() <= 50);
    assert!(copied_bytes <= 10 * 1024 * 1024);
    assert!(report.skipped.iter().any(|reason| reason.contains("total")));
    assert!(report.skipped.iter().any(|reason| reason.contains("count")));
}

#[test]
fn roots_replaced_with_filesystem_root_never_manage_descendants() {
    let (dir, project, folder) = folders();
    let configured = dir.path().join("configured");
    let default = project.join(".markhor-worktrees");

    std::fs::create_dir_all(&configured).unwrap();
    let stale_roots = vec![std::fs::canonicalize(&configured).unwrap()];

    std::fs::remove_dir(&configured).unwrap();
    std::os::unix::fs::symlink("/", &configured).unwrap();
    std::os::unix::fs::symlink("/", &default).unwrap();

    let config = WorktreeConfig {
        root: Some(configured),
        ..Default::default()
    };
    let roots = managed_roots(&project, &config);

    assert!(roots.is_empty(), "{roots:?}");
    assert!(!is_managed(&folder, &stale_roots));
    assert!(!is_managed(&folder, &[std::path::PathBuf::from("/")]));
}

#[tokio::test]
async fn default_root_resolving_inside_git_is_refused_before_creation() {
    use crate::worktree::add::{AddRequest, add_worktree};
    use markhor_contract::ids::{ConversationId, ProjectId};

    let (_dir, project, _folder) = folders();

    for args in [
        vec!["init", "-q", "-b", "main"],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@markhor.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "first",
        ],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(&project)
            .args(args)
            .output()
            .unwrap();

        assert!(output.status.success());
    }

    std::os::unix::fs::symlink(project.join(".git"), project.join(".markhor-worktrees")).unwrap();

    let result = add_worktree(AddRequest {
        project: &project,
        project_id: ProjectId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        title: None,
        base: None,
        config: &WorktreeConfig::default(),
        copy_paths: &[],
    })
    .await;

    assert!(
        matches!(result, Err(error) if error.code() == markhor_contract::reply::ErrorCode::Invalid)
    );
}

#[test]
fn env_copy_refuses_linked_source_parents_and_destination_roots() {
    let (dir, project, folder) = folders();
    let actual = project.join("actual");
    let linked_folder = std::fs::canonicalize(dir.path())
        .unwrap()
        .join("linked-worktree");

    std::fs::create_dir_all(&actual).unwrap();
    std::fs::write(actual.join(".env"), "SECRET=1").unwrap();
    std::fs::write(project.join(".env"), "SECRET=2").unwrap();
    std::os::unix::fs::symlink(&actual, project.join("linked")).unwrap();
    std::os::unix::fs::symlink(&folder, &linked_folder).unwrap();

    let source = copy_env_files(&project, &folder, &["linked/.env".into()]);
    let destination = copy_env_files(&project, &linked_folder, &[".env".into()]);

    assert!(source.copied.is_empty());
    assert!(destination.copied.is_empty());
    assert!(!folder.join("linked/.env").exists());
    assert!(!folder.join(".env").exists());
}

#[test]
fn env_copy_refuses_a_replaced_worktree_root_ancestor() {
    let (dir, project, _folder) = folders();
    let base = std::fs::canonicalize(dir.path()).unwrap();
    let parent = base.join("managed");
    let outside = base.join("outside");
    let target = parent.join("chat");

    std::fs::create_dir_all(&target).unwrap();
    std::fs::create_dir_all(outside.join("chat")).unwrap();
    std::fs::write(project.join(".env"), "SECRET=1").unwrap();
    std::fs::rename(&parent, base.join("original")).unwrap();
    std::os::unix::fs::symlink(&outside, &parent).unwrap();

    let report = copy_env_files(&project, &target, &[".env".into()]);

    assert!(report.copied.is_empty());
    assert!(!outside.join("chat/.env").exists());
}
