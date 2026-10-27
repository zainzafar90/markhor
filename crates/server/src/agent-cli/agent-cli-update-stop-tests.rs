use std::os::unix::process::CommandExt;
use std::process::Command;

use zenro_contract::agent_cli::UpdateOutcome;
use zenro_contract::harness::Harness;

use super::interrupted_updates;
use crate::agent_cli::update_state::Updates;
use crate::process::leftovers::stop_leftover_processes;
use crate::process::marker::read_start_marker;
use crate::process::shared::{record_shared, update_key};
use crate::store::handle::Store;

#[tokio::test]
async fn an_updater_a_crash_left_is_stopped_at_boot_and_reads_as_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("zenro.db")).await.unwrap();
    let mut child = Command::new("sleep")
        .arg("60")
        .process_group(0)
        .spawn()
        .unwrap();
    let group = child.id();
    let marker = read_start_marker(group).unwrap().unwrap();
    let key = update_key(Harness::Codex);

    store
        .write(move |tx| record_shared(tx, &key, group, &marker))
        .await
        .unwrap();

    let interrupted = interrupted_updates(&store).await.unwrap();

    stop_leftover_processes(&store).await.unwrap();

    assert_eq!(interrupted, vec![Harness::Codex]);
    assert!(!child.wait().unwrap().success(), "the updater kept running");
    assert!(interrupted_updates(&store).await.unwrap().is_empty());
}

#[test]
fn an_interrupted_update_is_unknown_and_holds_no_queue() {
    let updates = Updates::default();

    updates.interrupted(Harness::Codex, "t0".to_owned());

    let view = updates.view(Harness::Codex).unwrap();

    assert_eq!(view.outcome, UpdateOutcome::Unknown);
    assert!(updates.running().is_empty());
}
