use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use markhor_contract::agent_cli::{AgentCliStatus, AgentCliView, SignInState};
use markhor_contract::harness::Harness;

use super::{ProbeCache, TTL};
use crate::agent_cli::spec::{CliSpec, MANAGED};

const AGENTS: usize = MANAGED.len();

fn view(spec: &CliSpec) -> AgentCliView {
    AgentCliView {
        harness: spec.harness,
        status: AgentCliStatus::Ready,
        enabled: true,
        binary_path: None,
        off_path_at: None,
        version: None,
        minimum_version: spec.minimum.to_string(),
        sign_in: SignInState::SignedIn,
        account: None,
        providers: Vec::new(),
        fix: None,
        update_command: spec.update_command(),
        login_command: spec.login_command.to_owned(),
        install_command: None,
        checked_at: String::new(),
        update: None,
        latest_version: None,
        update_available: None,
    }
}

async fn counted(cache: &ProbeCache, now: Instant, force: bool, count: &AtomicUsize) -> usize {
    let views = cache
        .views(now, force, |spec| async move {
            count.fetch_add(1, Ordering::SeqCst);

            view(spec)
        })
        .await;

    views.len()
}

#[tokio::test]
async fn opening_the_page_twice_within_ten_minutes_probes_each_agent_once() {
    let cache = ProbeCache::default();
    let count = AtomicUsize::new(0);
    let start = Instant::now();

    assert_eq!(counted(&cache, start, false, &count).await, AGENTS);
    assert_eq!(
        counted(&cache, start + Duration::from_secs(599), false, &count).await,
        AGENTS
    );
    assert_eq!(count.load(Ordering::SeqCst), AGENTS);
}

#[tokio::test]
async fn two_opens_at_the_same_moment_share_one_round_of_probes() {
    let cache = ProbeCache::default();
    let count = AtomicUsize::new(0);
    let start = Instant::now();

    let (first, second) = tokio::join!(
        counted(&cache, start, false, &count),
        counted(&cache, start, false, &count)
    );

    assert_eq!((first, second), (AGENTS, AGENTS));
    assert_eq!(count.load(Ordering::SeqCst), AGENTS);
}

#[tokio::test]
async fn refresh_probes_again_and_so_does_the_eleventh_minute() {
    let cache = ProbeCache::default();
    let count = AtomicUsize::new(0);
    let start = Instant::now();

    counted(&cache, start, false, &count).await;
    counted(&cache, start, true, &count).await;
    counted(&cache, start + TTL, false, &count).await;

    assert_eq!(count.load(Ordering::SeqCst), AGENTS * 3);
}

#[tokio::test]
async fn an_invalidated_agent_alone_is_probed_on_the_next_read() {
    let cache = ProbeCache::default();
    let count = AtomicUsize::new(0);
    let start = Instant::now();

    counted(&cache, start, false, &count).await;
    cache.invalidate(Harness::Codex);
    counted(&cache, start, false, &count).await;

    assert_eq!(count.load(Ordering::SeqCst), AGENTS + 1);
}
