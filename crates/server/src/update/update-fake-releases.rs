use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use tokio::sync::{Notify, watch};

use crate::dispatch::active_runs::ActiveRuns;
use crate::update::asset::this_asset;
use crate::update::service::Updates;
use crate::update::signing::test_key::{sign, throwaway};
use crate::update::source::from_override;
use crate::update::state::Install;

pub enum Signed {
    Matching,
    ByAnotherKey,
    BuildHasNoKey,
}

pub fn running() -> watch::Receiver<bool> {
    watch::channel(false).1
}

pub fn wake() -> Arc<Notify> {
    Arc::new(Notify::new())
}

/* a fake releases repo on loopback */
async fn fake_repo(latest: &'static str, asks: Arc<AtomicUsize>, sums: (String, String)) -> String {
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
    let (wrong_sum, signature) = sums;
    let app = Router::new()
        .route("/releases/latest", get(latest_route))
        .route(
            &format!("/releases/latest/download/{asset}.sha256"),
            get(move || async move { wrong_sum }),
        )
        .route(
            &format!("/releases/latest/download/{asset}.sha256.sig"),
            get(move || async move { signature }),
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

pub async fn signed_updates(
    current: Option<&str>,
    latest: &'static str,
    signed: Signed,
) -> (Arc<Updates>, Arc<AtomicUsize>, tempfile::TempDir) {
    let asks = Arc::new(AtomicUsize::new(0));
    let wrong_sum = format!("{}  {}\n", "0".repeat(64), this_asset().unwrap_or("none"));
    let ((signer, key), (other, _)) = (throwaway(), throwaway());
    let signature = match signed {
        Signed::ByAnotherKey => sign(&other, wrong_sum.as_bytes()),
        Signed::Matching | Signed::BuildHasNoKey => sign(&signer, wrong_sum.as_bytes()),
    };
    let base = fake_repo(latest, asks.clone(), (wrong_sum, signature)).await;
    let dir = tempfile::tempdir().unwrap();
    let source = match signed {
        Signed::BuildHasNoKey => from_override(Some(&base)).unwrap(),
        Signed::Matching | Signed::ByAnotherKey => {
            from_override(Some(&base)).unwrap().with_key(key)
        }
    };
    let updates = Updates::new(
        current.map(str::to_owned),
        source,
        dir.path().join("update"),
    );

    (Arc::new(updates), asks, dir)
}

pub async fn failed_install(updates: &Arc<Updates>) -> String {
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

    message
}
