use std::ffi::OsString;
use std::path::Path;

use markhor_contract::ids::{ConversationId, TerminalId};
use tokio::sync::watch;

use crate::op_error::OpError;
use crate::process::owned::owned_processes;
use crate::store::handle::Store;
use crate::terminal::config::TerminalConfig;
use crate::terminal::pty::Launch;
use crate::terminal::registry::{OpenSpec, Terminals};

struct World {
    terminals: Terminals,
    store: Store,
    dir: tempfile::TempDir,
    _stop: watch::Sender<bool>,
}

async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
    let (_stop, shutdown) = watch::channel(false);
    let config = TerminalConfig {
        shell: "/bin/sh".into(),
        env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
        public_bind: false,
    };

    World {
        terminals: Terminals::new(store.clone(), shutdown, config),
        store,
        dir,
        _stop,
    }
}

fn spec(id: TerminalId, folder: &Path) -> OpenSpec {
    OpenSpec {
        id,
        conversation: ConversationId::new_v7(),
        owner: "test".to_owned(),
        started_at: "2026-10-28T09:00:00.000Z".to_owned(),
        launch: Launch {
            shell: "/bin/sh".into(),
            args: vec!["-l".into()],
            folder: folder.to_path_buf(),
            env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
            hidden: Vec::new(),
            cols: 80,
            rows: 24,
        },
    }
}

#[tokio::test]
async fn an_opened_shell_is_already_recorded_for_the_crash_sweep() {
    let world = world().await;
    let id = TerminalId::new_v7();

    world
        .terminals
        .open(spec(id, world.dir.path()))
        .await
        .unwrap();

    let recorded = world
        .store
        .read(|conn| owned_processes(conn))
        .await
        .unwrap();

    world.terminals.close(id).await.unwrap();
    assert_eq!(recorded.len(), 1);
}

#[tokio::test]
async fn a_shell_whose_group_cannot_be_recorded_is_refused_and_not_left_running() {
    let world = world().await;
    let id = TerminalId::new_v7();

    world
        .store
        .write(|tx| {
            tx.execute_batch("DROP TABLE owned_processes")?;

            Ok(())
        })
        .await
        .unwrap();

    let refused = world.terminals.open(spec(id, world.dir.path())).await;

    assert!(matches!(refused, Err(OpError::Persistence(_))));
    assert!(world.terminals.get(id).is_none());
}

#[tokio::test]
async fn archiving_waits_until_the_shell_no_longer_blocks_worktree_cleanup() {
    let world = world().await;
    let id = TerminalId::new_v7();
    let opening = spec(id, world.dir.path());
    let chat = opening.conversation;

    world.terminals.open(opening).await.unwrap();

    let session = world.terminals.get(id).unwrap();
    let mut ending = Box::pin(world.terminals.end_chat(chat));

    std::future::poll_fn(|cx| {
        assert!(std::future::Future::poll(ending.as_mut(), cx).is_pending());

        std::task::Poll::Ready(())
    })
    .await;
    ending.await.unwrap();

    assert!(!world.terminals.has_live());
    assert!(world.terminals.live_conversations().is_empty());
    assert_eq!(
        session.info().ended.unwrap().reason,
        markhor_contract::terminal::EndReason::ChatArchived
    );
}

#[tokio::test]
async fn a_shell_opened_after_a_change_gets_the_new_idle_limit() {
    let world = world().await;
    let id = TerminalId::new_v7();

    assert_eq!(world.terminals.idle_limit().as_secs(), 12 * 3600);

    world
        .terminals
        .set_idle_limit(std::time::Duration::from_secs(3600));
    world
        .terminals
        .open(spec(id, world.dir.path()))
        .await
        .unwrap();

    assert_eq!(world.terminals.get(id).unwrap().idle_limit.as_secs(), 3600);
}
