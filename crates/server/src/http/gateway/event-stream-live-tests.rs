use markhor_contract::ids::RunId;

use super::*;

fn run() -> RunId {
    RunId(uuid::Uuid::nil())
}

#[tokio::test]
async fn a_joining_viewer_gets_the_tail_then_live_deltas_and_none_after_finish() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = Store::open(&dir.path().join("markhor.db"))
        .await
        .expect("store");
    let live = store.live_outputs();

    live.push(run(), "t".to_owned(), "before\n".to_owned());

    let mut feed = LiveFeed::open(&store, true);

    assert!(feed.next_tail().is_some());
    assert!(feed.next_tail().is_none());

    live.push(run(), "t".to_owned(), "after\n".to_owned());

    assert!(matches!(feed.next_delta().await, Some(Ok(_))));

    live.finish_run(run());

    assert!(LiveFeed::open(&store, true).next_tail().is_none());
}

#[tokio::test]
async fn an_older_client_gets_no_live_frames() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = Store::open(&dir.path().join("markhor.db"))
        .await
        .expect("store");

    store
        .live_outputs()
        .push(run(), "t".to_owned(), "x\n".to_owned());

    let mut feed = LiveFeed::open(&store, false);

    assert!(feed.next_tail().is_none());
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(50), feed.next_delta())
            .await
            .is_err()
    );
    assert!(!wants_live(&HeaderMap::new()));
}
