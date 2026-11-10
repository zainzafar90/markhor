use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use markhor_contract::ids::RunId;
use tokio::sync::{Notify, watch};

use crate::dispatch::active_runs::ActiveRuns;
use crate::update::asset::this_asset;
use crate::update::service::Updates;
use crate::update::source::from_override;
use crate::update::state::{Install, Refusal, Release};

const CURRENT: &str = "v0.1.0-719-g47275f2d";
const NEWER: &str = "v0.1.0-800-gabcdef12";

fn running() -> watch::Receiver<bool> {
    watch::channel(false).1
}

fn wake() -> Arc<Notify> {
    Arc::new(Notify::new())
}

/* a fake releases repo on loopback */
async fn fake_repo(latest: &'static str, asks: Arc<AtomicUsize>) -> String {
    let asset = this_asset().unwrap_or("none");
    let latest_route = move || {
        asks.fetch_add(1, Ordering::SeqCst);

        async move {
            (
                StatusCode::OK,
                format!(r#"{{"tag_name":"{latest}","html_url":"x"}}"#),
            )
        }
    };
    let wrong_sum = format!("{}  {asset}\n", "0".repeat(64));
    let app = Router::new()
        .route("/releases/latest", get(latest_route))
        .route(
            &format!("/releases/latest/download/{asset}.sha256"),
            get(move || async move { wrong_sum }),
        )
        .route(
            &format!("/releases/latest/download/{asset}"),
            get(|| async { "not the package" }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move { axum::serve(listener, app).await });

    format!("http://{addr}")
}

async fn updates(
    current: Option<&str>,
    latest: &'static str,
) -> (Arc<Updates>, Arc<AtomicUsize>, tempfile::TempDir) {
    let asks = Arc::new(AtomicUsize::new(0));
    let base = fake_repo(latest, asks.clone()).await;
    let dir = tempfile::tempdir().unwrap();
    let source = from_override(Some(&base)).unwrap();
    let updates = Updates::new(
        current.map(str::to_owned),
        source,
        dir.path().join("update"),
    );

    (Arc::new(updates), asks, dir)
}

#[tokio::test]
async fn a_newer_tag_in_the_repo_is_offered_to_owners_only() {
    let (updates, _, _dir) = updates(Some(CURRENT), NEWER).await;

    updates.check(false).await;

    let owner = updates.status(true);
    let Release::Available {
        latest, notes_url, ..
    } = &owner.release
    else {
        panic!("expected an update, got {:?}", owner.release);
    };

    assert_eq!(latest, NEWER);
    assert!(notes_url.ends_with(&format!("/releases/tag/{NEWER}")));
    assert_eq!(owner.current.as_deref(), Some(CURRENT));
    assert_eq!(owner.can_install, this_asset().is_some());
    assert!(!updates.status(false).can_install);
}

#[tokio::test]
async fn the_same_tag_is_up_to_date_and_on_demand_checks_are_coalesced() {
    let (updates, asks, _dir) = updates(Some(CURRENT), CURRENT).await;

    updates.check(true).await;
    updates.check(true).await;

    assert!(matches!(
        updates.status(true).release,
        Release::UpToDate { .. }
    ));
    assert!(!updates.status(true).can_install);
    assert_eq!(asks.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn source_builds_never_ask_and_never_offer() {
    let (updates, asks, _dir) = updates(None, NEWER).await;

    updates.check(true).await;

    let status = updates.status(true);

    assert_eq!(status.release, Release::SourceBuild);
    assert_eq!(status.current, None);
    assert!(!status.can_install);
    assert_eq!(
        updates.start_install(Arc::new(ActiveRuns::default()), wake(), running()),
        Err(Refusal::SourceBuild)
    );
    assert_eq!(asks.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_running_chat_refuses_the_update() {
    let (updates, _, _dir) = updates(Some(CURRENT), NEWER).await;
    let runs = Arc::new(ActiveRuns::default());
    let _interrupt = runs.register(RunId::new_v7());

    updates.check(false).await;

    assert_eq!(
        updates.start_install(runs, wake(), running()),
        Err(Refusal::RunsActive(1))
    );
    assert_eq!(updates.status(true).install, Install::Idle);
}

#[tokio::test]
async fn a_package_that_fails_its_checksum_is_never_installed() {
    if this_asset().is_none() {
        return;
    }

    let (updates, _, dir) = updates(Some(CURRENT), NEWER).await;

    updates.check(false).await;
    updates
        .start_install(Arc::new(ActiveRuns::default()), wake(), running())
        .unwrap();

    let mut install = updates.status(true).install;

    for _ in 0..100 {
        if !install.in_progress() {
            break;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
        install = updates.status(true).install;
    }

    let Install::Failed { message } = install else {
        panic!("expected a failure, got {install:?}");
    };

    assert!(message.contains("checksum"), "{message}");
    assert!(!dir.path().join("update/package").exists());
    assert!(!dir.path().join("update/attempt.json").exists());
}
