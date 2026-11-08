#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::conversation::folder::settled_folder;
use crate::git::chat::load_chat;
use crate::worktree::move_state::{prepare, transferred};
use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn files_and_git_wait_while_the_chat_has_a_pending_move() {
    let world = world().await;
    let (chat, id) = (world.chat, world.id);
    let store = &world.ctx.store;

    assert!(
        store
            .read(move |conn| settled_folder(conn, chat))
            .await
            .is_ok()
    );
    assert!(load_chat(store, chat).await.is_ok());

    let record = store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();
    let target = world.project.to_str().unwrap().to_owned();

    store
        .write(move |tx| {
            prepare(tx, chat, &record, &target)?;
            transferred(tx, chat)
        })
        .await
        .unwrap();

    assert!(
        store
            .read(move |conn| settled_folder(conn, chat))
            .await
            .is_err()
    );
    assert!(load_chat(store, chat).await.is_err());
}
