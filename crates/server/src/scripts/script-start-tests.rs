use std::future::Future;
use std::task::Poll;
use std::time::Duration;

use markhor_contract::ids::ScriptRunId;
use markhor_contract::project_script::StartScriptRun;
use tokio::sync::{oneshot, watch};

use crate::scripts::runner::ScriptRunner;
use crate::scripts::start::start_run;
use crate::scripts::test_store::prepared;

#[tokio::test]
async fn cancelling_the_caller_cannot_strand_a_committed_script_without_launching() {
    let dir = tempfile::tempdir().unwrap();
    let (store, chat) = prepared(dir.path()).await;
    let (_shutdown, closing) = watch::channel(false);
    let runner = ScriptRunner::new(store.clone(), closing);
    let folders = crate::dispatch::folder_locks::FolderLocks::new(std::sync::Arc::new(
        tokio::sync::Notify::new(),
    ));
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

    let run_id = ScriptRunId::new_v7();
    let body = StartScriptRun {
        run_id,
        name: "test".to_owned(),
    };
    let mut request = Box::pin(start_run(&store, &runner, &folders, chat, body));

    std::future::poll_fn(|cx| {
        assert!(request.as_mut().poll(cx).is_pending());

        Poll::Ready(())
    })
    .await;
    drop(request);
    release.send(()).unwrap();
    blocker.await.unwrap();

    tokio::time::sleep(Duration::from_millis(700)).await;

    let launched = std::fs::read_to_string(dir.path().join("launched.txt"));
    let again = start_run(
        &store,
        &runner,
        &folders,
        chat,
        StartScriptRun {
            run_id,
            name: "test".to_owned(),
        },
    )
    .await
    .unwrap();

    assert!(again.replayed);
    assert_eq!(launched.ok().as_deref(), Some("launched\n"));
}
