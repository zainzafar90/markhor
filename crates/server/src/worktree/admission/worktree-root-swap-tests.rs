#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::worktree::add::AddRequest;
use crate::worktree::base::resolve_base;
use crate::worktree::config::WorktreeConfig;
use crate::worktree::create::create;
use crate::worktree::move_test_world::world;
use crate::worktree::root::folder_for;
use markhor_contract::ids::{ConversationId, ProjectId};

#[tokio::test]
async fn git_creation_and_env_copy_stay_on_the_pinned_root_after_a_swap() {
    let world = world().await;
    let root = world.project.join("managed");
    let moved = world.project.join("original");
    let outside = world.project.join("outside");
    let config = WorktreeConfig {
        root: Some(root.clone()),
        ..Default::default()
    };
    let project = ProjectId::new_v7();
    let chat = ConversationId::new_v7();
    let pin = folder_for(&world.project, project, chat, &config).unwrap();
    let base = resolve_base(&world.project, None).await.unwrap();

    std::fs::create_dir_all(outside.join(project.to_string())).unwrap();
    std::fs::rename(&root, &moved).unwrap();
    std::os::unix::fs::symlink(&outside, &root).unwrap();

    let request = AddRequest {
        project: &world.project,
        project_id: project,
        conversation_id: chat,
        title: None,
        base: None,
        config: &config,
        copy_paths: &[],
    };

    create(&request, &base, &pin, None).await.unwrap();
    std::fs::write(world.project.join(".env"), "TEST=1").unwrap();

    let target = pin.folder().unwrap();
    let report =
        crate::worktree::env_copy::copy_env_to_pinned(&world.project, &target, &[".env".into()]);
    let actual = moved.join(project.to_string()).join(chat.to_string());

    assert_eq!(report.copied, [".env"]);
    assert!(actual.join(".git").exists());
    assert_eq!(
        std::fs::read_to_string(actual.join(".env")).unwrap(),
        "TEST=1"
    );
    assert!(
        !outside
            .join(project.to_string())
            .join(chat.to_string())
            .exists()
    );
    assert_eq!(pin.path().unwrap(), actual);
}
