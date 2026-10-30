use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan};
use markhor_contract::adapter::ProbeError;

use super::*;

async fn ask(catalog: &CommandCatalog, fake: &Arc<FakeAdapter>, cwd: &str) -> Listed {
    catalog
        .list((Harness::Claude, None), fake.clone(), Path::new(cwd))
        .await
}

async fn started(fake: &FakeAdapter, count: usize) {
    tokio::time::timeout(Duration::from_secs(2), async {
        while fake.probes.commands_asked() < count {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn different_folders_cannot_start_more_than_four_concurrent_probes() {
    let catalog = Arc::new(CommandCatalog::default());
    let fake = FakeAdapter::new(Barriers::new());
    let mut tasks = tokio::task::JoinSet::new();

    for at in 0..16 {
        fake.probes.push_commands(ProbePlan::Hang);

        let catalog = catalog.clone();
        let fake = fake.clone();

        tasks.spawn(async move { ask(&catalog, &fake, &format!("/{at}")).await });
    }

    started(&fake, 4).await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    assert_eq!(fake.probes.commands_asked(), 4);
}

#[tokio::test]
async fn evicting_cached_folders_never_evicts_an_inflight_probe_owner() {
    let catalog = Arc::new(CommandCatalog::default());
    let fake = FakeAdapter::new(Barriers::new());

    fake.probes.push_commands(ProbePlan::Hang);

    let task = {
        let catalog = catalog.clone();
        let fake = fake.clone();

        tokio::spawn(async move { ask(&catalog, &fake, "/held").await })
    };

    started(&fake, 1).await;

    for at in 0..MAX_SLOTS {
        ask(&catalog, &fake, &format!("/{at}")).await;
    }

    let again = {
        let catalog = catalog.clone();
        let fake = fake.clone();

        tokio::spawn(async move { ask(&catalog, &fake, "/held").await })
    };

    tokio::time::sleep(Duration::from_millis(100)).await;

    assert_eq!(fake.probes.commands_asked(), MAX_SLOTS + 1);
    task.abort();
    again.abort();
}

#[tokio::test]
async fn failures_are_cached_briefly_so_mounting_composers_cannot_retry_storm() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());

    for _ in 0..2 {
        fake.probes
            .push_commands(ProbePlan::Answer(Err(ProbeError::Failed("down".into()))));
    }

    let first = ask(&catalog, &fake, "/one").await;
    let again = ask(&catalog, &fake, "/one").await;

    assert_eq!(first.problem.as_deref(), Some("down"));
    assert_eq!(again, first);
    assert_eq!(fake.probes.commands_asked(), 1);
}

#[tokio::test]
async fn abandoned_and_timed_out_requests_keep_admission_until_native_cleanup_finishes() {
    let catalog = Arc::new(CommandCatalog::default());
    let fake = FakeAdapter::new(Barriers::new());
    let mut tasks = tokio::task::JoinSet::new();

    for at in 0..4 {
        fake.probes.push_commands(ProbePlan::Hang);

        let catalog = catalog.clone();
        let fake = fake.clone();

        tasks.spawn(async move { ask(&catalog, &fake, &format!("/{at}")).await });
    }

    started(&fake, 4).await;
    tasks.abort_all();
    tokio::time::sleep(PROBE_DEADLINE + Duration::from_millis(100)).await;

    let refused = ask(&catalog, &fake, "/another").await;

    assert!(refused.problem.is_some());
    assert_eq!(fake.probes.commands_asked(), 4);
}
