use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan};

use super::*;

fn models(id: &str) -> ProbedModels {
    ProbedModels {
        source: ModelSource::Agent,
        models: vec![ModelInfo {
            id: id.to_owned(),
            label: id.to_owned(),
            is_default: true,
            efforts: None,
            context_window: None,
            accepts_images: None,
        }],
    }
}

async fn ask(catalog: &ModelCatalog, fake: &Arc<FakeAdapter>) -> AgentModels {
    let adapter: Arc<dyn Adapter> = fake.clone();
    let mut listed = catalog
        .list(vec![(Harness::Codex, adapter)], Path::new("/"))
        .await;

    listed.remove(0)
}

#[tokio::test]
async fn a_fresh_list_is_served_from_memory_until_the_ttl() {
    let fake = FakeAdapter::new(Barriers::new());
    let catalog = ModelCatalog::new(MODELS_TTL);

    fake.probes
        .push_models(ProbePlan::Answer(Ok(models("gpt-a"))));

    let first = ask(&catalog, &fake).await;
    let second = ask(&catalog, &fake).await;

    assert_eq!(first.source, Some(ModelSource::Agent));
    assert!(first.fetched_at.is_some());
    assert_eq!(second, first);
    assert_eq!(fake.probes.models_asked(), 1);
}

#[tokio::test]
async fn a_hung_probe_times_out_to_the_last_good_list() {
    let fake = FakeAdapter::new(Barriers::new());
    let catalog = ModelCatalog::new(Duration::ZERO);

    fake.probes
        .push_models(ProbePlan::Answer(Ok(models("gpt-a"))));
    fake.probes.push_models(ProbePlan::Hang);

    let good = ask(&catalog, &fake).await;
    let started = Instant::now();
    let stale = ask(&catalog, &fake).await;

    assert!(started.elapsed() < PROBE_TIMEOUT_CEILING);
    assert_eq!(stale.source, Some(ModelSource::Cache));
    assert_eq!(stale.models, good.models);
    assert_eq!(stale.fetched_at, good.fetched_at);
    assert_eq!(
        stale.problem.as_deref(),
        Some("model list timed out after 5s")
    );
}

#[tokio::test]
async fn no_list_ever_is_unknown_not_empty() {
    let fake = FakeAdapter::new(Barriers::new());
    let catalog = ModelCatalog::new(MODELS_TTL);

    fake.probes
        .push_models(ProbePlan::Answer(Err(ProbeError::Unavailable(
            "no OpenCode server is running".to_owned(),
        ))));

    let unknown = ask(&catalog, &fake).await;
    let unsupported = ask(&catalog, &fake).await;

    assert_eq!(unknown.source, None);
    assert_eq!(unknown.models, None);
    assert_eq!(
        unknown.problem.as_deref(),
        Some("no OpenCode server is running")
    );
    assert_eq!(unsupported.models, None);
    assert_eq!(unsupported, unknown);
    assert_eq!(fake.probes.models_asked(), 1);
}

const PROBE_TIMEOUT_CEILING: Duration = Duration::from_secs(8);
