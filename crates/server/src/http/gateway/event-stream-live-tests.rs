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

fn frame(tool: &str, text: &str, replace: bool) -> LiveOutput {
    LiveOutput {
        run_id: run(),
        tool_id: tool.to_owned(),
        text: text.to_owned(),
        replace,
    }
}

#[test]
fn merging_joins_a_tools_frames_and_a_snapshot_resets_them() {
    let mut held = Vec::new();

    merge(&mut held, frame("a", "1\n", false));
    merge(&mut held, frame("b", "x\n", false));
    merge(&mut held, frame("a", "2\n", false));

    assert_eq!(held.len(), 2);
    assert_eq!(held[0].text, "1\n2\n");

    merge(&mut held, frame("a", "snap\n", true));
    merge(&mut held, frame("a", "3\n", false));

    assert_eq!(held[0].text, "snap\n3\n");
    assert!(held[0].replace);
}

#[test]
fn merging_folds_progress_lines() {
    let mut held = Vec::new();

    merge(&mut held, frame("a", "50%\r", false));
    merge(&mut held, frame("a", "60%\r", false));

    assert_eq!(held[0].text, "60%\r");
}

#[tokio::test]
async fn a_flood_of_tiny_deltas_makes_one_frame_per_window() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = Store::open(&dir.path().join("markhor.db"))
        .await
        .expect("store");
    let mut feed = LiveFeed::open(&store, true);

    for n in 0..200 {
        store
            .live_outputs()
            .push(run(), "t".to_owned(), format!("l{n}\n"));
    }

    assert!(matches!(feed.next_delta().await, Some(Ok(_))));
    assert!(
        tokio::time::timeout(COALESCE * 3, feed.next_delta())
            .await
            .is_err(),
        "the 200 deltas were one frame"
    );
}

#[tokio::test]
async fn clone_progress_reaches_only_asking_viewers() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = Store::open(&dir.path().join("markhor.db"))
        .await
        .expect("store");
    let mut live = CloneFeed::open(&store, true);
    let mut older = CloneFeed::open(&store, false);

    store.live_outputs().clone_progress(CloneProgress {
        project_id: markhor_contract::ids::ProjectId(uuid::Uuid::nil()),
        phase: "Receiving objects".to_owned(),
        percent: Some(5),
    });

    assert!(live.next().await.is_ok());
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(50), older.next())
            .await
            .is_err()
    );
}

#[test]
fn clone_progress_needs_its_own_parameter() {
    let live = header_map("text/event-stream; markhor-live-output=1");
    let asked = header_map("text/event-stream; markhor-clone-progress=1");

    assert!(!wants_clone_progress(&live));
    assert!(wants_clone_progress(&asked));
    assert!(!wants_clone_progress(&HeaderMap::new()));
}

fn header_map(accept: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();

    headers.insert("accept", axum::http::HeaderValue::from_static(accept));

    headers
}
