use std::time::Duration;

use axum::http::{HeaderMap, HeaderValue};
use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;

use super::*;

async fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = Store::open(&dir.path().join("markhor.db"))
        .await
        .expect("store");

    (dir, store)
}

fn task() -> BackgroundTask {
    BackgroundTask {
        id: "t1".to_owned(),
        kind: BackgroundTaskKind::Command,
        description: "pnpm dev".to_owned(),
    }
}

#[tokio::test]
async fn a_change_reaches_only_asking_viewers() {
    let (_dir, store) = store().await;
    let mut asked = BackgroundFeed::open(&store, true);
    let mut older = BackgroundFeed::open(&store, false);

    store
        .background_tasks()
        .set_tasks(ConversationId::new_v7(), Harness::Claude, vec![task()]);

    assert!(asked.next().await.is_ok());
    assert!(
        tokio::time::timeout(Duration::from_millis(50), older.next())
            .await
            .is_err()
    );
}

#[test]
fn background_tasks_need_their_own_parameter() {
    let mut live = HeaderMap::new();
    let mut asked = HeaderMap::new();

    live.insert(
        "accept",
        HeaderValue::from_static("text/event-stream; markhor-live-output=1"),
    );
    asked.insert(
        "accept",
        HeaderValue::from_static("text/event-stream; markhor-background-tasks=1"),
    );

    assert!(!wants_background_tasks(&live));
    assert!(wants_background_tasks(&asked));
    assert!(!wants_background_tasks(&HeaderMap::new()));
}
