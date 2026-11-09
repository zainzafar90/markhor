use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan};
use markhor_contract::adapter::ProbeError;
use markhor_contract::agent_commands::AgentCommandKind;

use super::*;

fn named(name: &str) -> Vec<AgentCommand> {
    vec![AgentCommand {
        name: name.to_owned(),
        description: None,
        kind: AgentCommandKind::Command,
    }]
}

async fn ask(catalog: &CommandCatalog, fake: &Arc<FakeAdapter>, cwd: &str) -> Listed {
    let adapter: Arc<dyn Adapter> = fake.clone();

    catalog
        .list((Harness::Pi, None), adapter, Path::new(cwd))
        .await
}

#[tokio::test]
async fn a_fresh_list_is_reused_per_folder_without_asking_the_agent_again() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());

    fake.probes.push_commands(ProbePlan::Answer(Ok(named("a"))));
    fake.probes.push_commands(ProbePlan::Answer(Ok(named("b"))));

    let first = ask(&catalog, &fake, "/one").await;
    let again = ask(&catalog, &fake, "/one").await;
    let other = ask(&catalog, &fake, "/two").await;

    assert_eq!(first.commands, Some(named("a")));
    assert_eq!(again.commands, Some(named("a")));
    assert_eq!(other.commands, Some(named("b")));
    assert_eq!(fake.probes.commands_asked(), 2);
}

#[tokio::test]
async fn a_failed_read_keeps_the_last_list_and_says_why() {
    let catalog = CommandCatalog::new(Duration::ZERO);
    let fake = FakeAdapter::new(Barriers::new());
    let down = ProbeError::Failed("agent crashed".to_owned());

    fake.probes.push_commands(ProbePlan::Answer(Ok(named("a"))));
    fake.probes
        .push_commands(ProbePlan::Answer(Err(down.clone())));
    fake.probes.push_commands(ProbePlan::Answer(Err(down)));

    ask(&catalog, &fake, "/one").await;

    let stale = ask(&catalog, &fake, "/one").await;
    let unknown = ask(&catalog, &fake, "/never").await;

    assert_eq!(stale.commands, Some(named("a")));
    assert_eq!(stale.problem.as_deref(), Some("agent crashed"));
    assert_eq!(unknown.commands, None);
    assert!(unknown.problem.is_some());
}

#[tokio::test]
async fn an_agent_without_a_list_reads_as_empty_so_only_markhor_commands_show() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());
    let listed = ask(&catalog, &fake, "/one").await;

    assert_eq!(listed.commands, Some(Vec::new()));
    assert_eq!(listed.problem, None);
}

#[tokio::test]
async fn the_catalog_never_holds_more_folders_than_its_cap() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());

    for at in 0..=MAX_SLOTS {
        ask(&catalog, &fake, &format!("/{at}")).await;
    }

    let held = catalog.slots.lock().map(|slots| slots.len()).unwrap_or(0);

    assert_eq!(held, MAX_SLOTS);
}

#[tokio::test]
async fn a_pushed_list_replaces_the_cache_and_costs_no_probe() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());
    let key = (Harness::Pi, None, PathBuf::from("/one"));

    fake.probes.push_commands(ProbePlan::Answer(Ok(named("a"))));

    ask(&catalog, &fake, "/one").await;
    catalog.push(key, named("pushed"));

    let after = ask(&catalog, &fake, "/one").await;

    assert_eq!(after.commands, Some(named("pushed")));
    assert_eq!(after.problem, None);
    assert_eq!(fake.probes.commands_asked(), 1);
}

#[tokio::test]
async fn a_pushed_list_for_an_unseen_folder_is_served_without_a_probe() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());

    catalog.push((Harness::Pi, None, PathBuf::from("/new")), named("x"));

    let listed = ask(&catalog, &fake, "/new").await;

    assert_eq!(listed.commands, Some(named("x")));
    assert_eq!(fake.probes.commands_asked(), 0);
}

#[tokio::test]
async fn a_list_pushed_during_a_probe_outlives_the_older_probe_answer() {
    let catalog = Arc::new(CommandCatalog::default());
    let fake = FakeAdapter::new(Barriers::new());
    let key = (Harness::Pi, None, PathBuf::from("/one"));

    fake.probes.push_commands(ProbePlan::Hang);

    let probing = {
        let (catalog, fake) = (catalog.clone(), fake.clone());

        tokio::spawn(async move { ask(&catalog, &fake, "/one").await })
    };

    while fake.probes.commands_asked() == 0 {
        tokio::task::yield_now().await;
    }

    assert!(catalog.push(key, named("live")));
    fake.probes.release_commands(Ok(named("older")));

    assert_eq!(probing.await.unwrap().commands, Some(named("live")));
    assert_eq!(
        ask(&catalog, &fake, "/one").await.commands,
        Some(named("live"))
    );
    assert_eq!(fake.probes.commands_asked(), 1);
}

#[tokio::test]
async fn a_list_pushed_while_a_cache_hit_holds_the_lock_is_not_stranded() {
    let catalog = CommandCatalog::default();
    let fake = FakeAdapter::new(Barriers::new());
    let key = (Harness::Pi, None, PathBuf::from("/one"));

    fake.probes.push_commands(ProbePlan::Answer(Ok(named("a"))));
    ask(&catalog, &fake, "/one").await;

    let held = catalog.slot(key.clone()).unwrap();
    let guard = held.state.clone().lock_owned().await;

    assert!(catalog.push(key, named("live")));
    drop(guard);

    assert_eq!(
        ask(&catalog, &fake, "/one").await.commands,
        Some(named("live"))
    );
    assert_eq!(fake.probes.commands_asked(), 1);
}
