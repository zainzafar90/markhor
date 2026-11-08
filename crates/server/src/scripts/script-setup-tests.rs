use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use tokio::sync::{oneshot, watch};

use crate::adapter_select::Adapters;
use crate::conversation::create::CreateContext;
use crate::conversation::project::create_project_chat;
use crate::scripts::runner::ScriptRunner;
use crate::scripts::test_store::prepared;

fn git(root: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@markhor.invalid",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[tokio::test]
async fn cancelling_chat_creation_cannot_strand_its_committed_automatic_setup() {
    let dir = tempfile::tempdir().unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    std::fs::write(dir.path().join("fixture.txt"), "fixture").unwrap();
    git(dir.path(), &["add", "fixture.txt"]);

    let tree = git(dir.path(), &["write-tree"]);
    let commit = git(dir.path(), &["commit-tree", &tree, "-m", "fixture"]);

    git(dir.path(), &["update-ref", "refs/heads/main", &commit]);

    let (store, _) = prepared(dir.path()).await;

    let project: String = store
        .write(|tx| {
            tx.execute("UPDATE project_scripts SET name = 'setup'", [])?;

            Ok(tx.query_row("SELECT project_id FROM projects", [], |row| row.get(0))?)
        })
        .await
        .unwrap();

    let barriers = Barriers::new();
    let fake: Arc<dyn Adapter> = FakeAdapter::new(barriers.clone());
    let adapters = Adapters::new(vec![(Harness::Fake, fake)]).unwrap();
    let (_shutdown, closing) = watch::channel(false);
    let runner = ScriptRunner::new(store.clone(), closing.clone());

    let worktrees = crate::worktree::ctx::WorktreeCtx {
        store: store.clone(),
        barriers: barriers.clone(),
        folders: crate::dispatch::folder_locks::FolderLocks::new(Arc::new(
            tokio::sync::Notify::new(),
        )),
        terminals: crate::terminal::registry::Terminals::new(
            store.clone(),
            closing,
            crate::terminal::config::TerminalConfig::from_process(false),
        ),
        sizes: crate::worktree::size::SizeCache::default(),
        statuses: Default::default(),
    };

    let context = CreateContext {
        store: &store,
        data_dir: dir.path(),
        adapters: &adapters,
        barriers: &barriers,
        scripts: &runner,
        worktrees: &worktrees,
    };

    let chat = ConversationId::new_v7();

    let body = serde_json::from_value(serde_json::json!({
        "conversation_id": chat, "project_id": project, "mode": "worktree",
    }))
    .unwrap();

    barriers.arm(Point::AfterWorktreeAdd);

    let mut request = Box::pin(create_project_chat(
        &context,
        body,
        "setup".to_owned(),
        None,
    ));

    tokio::select! {
        () = barriers.wait_reached(Point::AfterWorktreeAdd) => {},
        result = &mut request => panic!("chat finished before barrier: {result:?}"),
    }

    let (locked, locking) = oneshot::channel();
    let (release, released) = std::sync::mpsc::channel();
    let blocker_store = store.clone();

    let blocker = tokio::spawn(async move {
        blocker_store
            .write(move |_| {
                locked.send(()).unwrap();
                released.recv().unwrap();

                Ok(())
            })
            .await
            .unwrap();
    });

    locking.await.unwrap();
    barriers.release(Point::AfterWorktreeAdd);

    std::future::poll_fn(|cx| {
        assert!(request.as_mut().poll(cx).is_pending());

        Poll::Ready(())
    })
    .await;

    drop(request);
    release.send(()).unwrap();
    blocker.await.unwrap();
    tokio::time::sleep(Duration::from_millis(700)).await;

    let folder: String = store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                [chat.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();

    assert_eq!(
        std::fs::read_to_string(Path::new(&folder).join("launched.txt"))
            .ok()
            .as_deref(),
        Some("launched\n")
    );

    runner.drain().await;
}
