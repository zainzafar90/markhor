/* cases from T3 Code (MIT): ProviderLatestVersions.test.ts */
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

const NEW: AgentVersion = AgentVersion::new(1, 4, 0);

async fn ask(
    cache: &LatestVersions,
    now: Instant,
    answer: Option<AgentVersion>,
    hits: &AtomicUsize,
) -> Option<AgentVersion> {
    cache
        .cached("pkg", now, || async {
            hits.fetch_add(1, Ordering::SeqCst);
            tokio::task::yield_now().await;

            answer
        })
        .await
}

#[tokio::test]
async fn a_found_version_is_kept_for_an_hour_and_a_missing_one_for_a_minute() {
    let cache = LatestVersions::default();
    let hits = AtomicUsize::new(0);
    let start = Instant::now();

    assert_eq!(ask(&cache, start, Some(NEW), &hits).await, Some(NEW));
    assert_eq!(
        ask(&cache, start + Duration::from_secs(3_599), None, &hits).await,
        Some(NEW)
    );
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    let later = start + FOUND_TTL;

    assert_eq!(ask(&cache, later, None, &hits).await, None);
    assert_eq!(
        ask(&cache, later + Duration::from_secs(59), Some(NEW), &hits).await,
        None
    );
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert_eq!(
        ask(&cache, later + MISSING_TTL, Some(NEW), &hits).await,
        Some(NEW)
    );
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn callers_racing_on_one_package_share_one_lookup() {
    let cache = LatestVersions::default();
    let hits = AtomicUsize::new(0);
    let now = Instant::now();
    let (first, second, third) = tokio::join!(
        ask(&cache, now, Some(NEW), &hits),
        ask(&cache, now, Some(NEW), &hits),
        ask(&cache, now, Some(NEW), &hits)
    );

    assert_eq!([first, second, third], [Some(NEW); 3]);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn clearing_makes_the_next_ask_look_again() {
    let cache = LatestVersions::default();
    let hits = AtomicUsize::new(0);
    let now = Instant::now();

    ask(&cache, now, Some(NEW), &hits).await;
    cache.clear();
    ask(&cache, now, Some(NEW), &hits).await;

    assert_eq!(hits.load(Ordering::SeqCst), 2);
}

#[test]
fn only_agents_that_ship_on_npm_have_a_package() {
    assert_eq!(package_of(Harness::Codex), Some("@openai/codex"));
    assert_eq!(package_of(Harness::Cursor), None);
}
