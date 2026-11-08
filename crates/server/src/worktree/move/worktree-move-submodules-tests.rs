#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::worktree::move_local::move_to_local;
use crate::worktree::move_submodules::{has_submodules, require_no_submodules};
use crate::worktree::move_test_world::{World, git, world};

fn add_submodule(world: &World) {
    let library = world._dir.path().join("library");

    std::fs::create_dir(&library).unwrap();
    git(&library, &["init", "-q", "-b", "main"]);
    std::fs::write(library.join("lib.txt"), "lib\n").unwrap();
    git(&library, &["add", "-A"]);
    git(&library, &["commit", "-qm", "library"]);
    git(
        &world.folder,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            library.to_str().unwrap(),
            "vendor",
        ],
    );
}

#[tokio::test]
async fn a_plain_worktree_has_no_submodules() {
    let world = world().await;

    assert!(!has_submodules(&world.folder).await.unwrap());
    assert!(require_no_submodules(&world.folder).await.is_ok());
}

#[tokio::test]
async fn a_worktree_with_a_submodule_is_refused_with_a_clear_message() {
    let world = world().await;

    add_submodule(&world);

    let error = require_no_submodules(&world.folder).await.unwrap_err();

    assert!(error.to_string().contains("submodules"), "{error}");
}

#[tokio::test]
async fn a_local_move_refuses_a_submodule_and_keeps_the_folder() {
    let world = world().await;

    add_submodule(&world);

    let error = move_to_local(&world.ctx, world.chat).await.unwrap_err();

    assert!(error.to_string().contains("submodules"), "{error}");
    assert!(world.folder.join("vendor/lib.txt").exists());
}
