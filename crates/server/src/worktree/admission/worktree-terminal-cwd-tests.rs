#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::worktree::KeepReason;
use markhor_contract::worktree_edit::ForceRemove;

use crate::terminal::pty::Launch;
use crate::terminal::registry::OpenSpec;
use crate::worktree::guards::live_reasons;
use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn shell_cd_from_another_chat_blocks_move_rename_reuse_and_force() {
    let world = world().await;
    let id = world.id;

    let record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    let terminal = TerminalId::new_v7();
    let elsewhere = tempfile::tempdir().unwrap();

    world
        .ctx
        .terminals
        .open(OpenSpec {
            id: terminal,
            conversation: ConversationId::new_v7(),
            owner: "test".into(),
            started_at: "now".into(),
            launch: Launch {
                shell: "/bin/sh".into(),
                args: vec!["-l".into()],
                folder: elsewhere.path().to_path_buf(),
                env: Vec::new(),
                hidden: Vec::new(),
                cols: 80,
                rows: 24,
            },
        })
        .await
        .unwrap();

    let session = world.ctx.terminals.get(terminal).unwrap();

    session
        .input(
            "test",
            0,
            format!("cd '{}'\nprintf 'ready\\n'\n", world.folder.display()).as_bytes(),
            || true,
        )
        .await
        .unwrap();

    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let cwd = crate::terminal::process_cwd::process_cwd(session.group()).unwrap();

            if cwd == world.folder {
                break;
            }

            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    assert!(
        live_reasons(&world.ctx, &record)
            .await
            .unwrap()
            .contains(&KeepReason::TerminalOpen)
    );

    assert!(
        crate::worktree::guards::require_idle(&world.ctx, &record)
            .await
            .is_err()
    );

    assert!(
        crate::worktree::force::force_remove(
            &world.ctx,
            id,
            ForceRemove {
                confirmation: Some(record.branch),
                uncommitted: 0,
                unpushed: 0
            }
        )
        .await
        .is_err()
    );

    assert!(
        crate::worktree::move_local::move_to_local(&world.ctx, world.chat)
            .await
            .is_err()
    );

    assert!(
        crate::worktree::rename::rename_branch(
            &world.ctx,
            id,
            markhor_contract::worktree_edit::RenameBranch {
                branch: "unsafe".into()
            }
        )
        .await
        .is_err()
    );

    crate::worktree::reuse_tests::abandon(&world).await;

    assert!(
        crate::worktree::reuse::admit_reuse(&world.ctx, Some(id), record.project_id)
            .await
            .is_err()
    );

    assert!(world.folder.exists());

    world.ctx.terminals.close(terminal).await.unwrap();
}
