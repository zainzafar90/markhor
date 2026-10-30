use std::os::unix::process::CommandExt;
use std::process::Command;

use markhor_contract::agent_cli::UpdateOutcome;
use markhor_contract::harness::Harness;

use super::interrupted_updates;
use crate::agent_cli::update_state::Updates;
use crate::process::leftovers::stop_leftover_processes;
use crate::process::marker::read_start_marker;
use crate::process::shared::{record_shared, update_key};
use crate::store::handle::Store;

#[tokio::test]
async fn an_updater_a_crash_left_is_stopped_at_boot_and_reads_as_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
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
    /* as init would: the dead leader is reaped */
    let reaper = std::thread::spawn(move || child.wait());

    stop_leftover_processes(&store).await.unwrap();

    assert_eq!(interrupted, vec![Harness::Codex]);
    assert!(
        !reaper.join().unwrap().unwrap().success(),
        "the updater kept running"
    );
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

#[test]
fn an_updater_boot_could_not_confirm_gone_keeps_its_agent_closed() {
    let updates = Updates::default();

    updates.unconfirmed(Harness::Codex, "t0".to_owned());

    assert_eq!(updates.running(), vec![Harness::Codex]);
    assert!(updates.running_groups().is_empty());
    assert_eq!(
        updates.view(Harness::Codex).unwrap().outcome,
        UpdateOutcome::Running
    );
}

#[tokio::test]
async fn a_group_whose_leader_is_gone_but_members_live_stays_recorded_after_the_sweep() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
    let mut leader = Command::new("sh")
        .args(["-c", "sleep 60 & sleep 1"])
        .process_group(0)
        .spawn()
        .unwrap();
    let group = leader.id();
    let marker = read_start_marker(group).unwrap().unwrap();
    let key = update_key(Harness::Codex);

    store
        .write(move |tx| record_shared(tx, &key, group, &marker))
        .await
        .unwrap();
    leader.wait().unwrap();
    stop_leftover_processes(&store).await.unwrap();

    let left = interrupted_updates(&store).await.unwrap();

    unsafe { libc::killpg(group as i32, libc::SIGKILL) };
    assert_eq!(left, vec![Harness::Codex], "the row was cleared");
}

#[tokio::test]
async fn a_leader_that_ends_on_term_while_a_resistant_member_lives_is_killed_before_its_row_goes() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
    let mut child = Command::new("sh")
        .args(["-c", "(trap '' TERM; sleep 60) & wait"])
        .process_group(0)
        .spawn()
        .unwrap();
    let group = child.id();

    std::thread::sleep(std::time::Duration::from_millis(300));

    let marker = read_start_marker(group).unwrap().unwrap();
    let key = update_key(Harness::Codex);

    store
        .write(move |tx| record_shared(tx, &key, group, &marker))
        .await
        .unwrap();

    let reaper = std::thread::spawn(move || child.wait());

    stop_leftover_processes(&store).await.unwrap();

    let left = interrupted_updates(&store).await.unwrap();
    let alive = crate::process::stop::group_alive(group as i32).unwrap();

    unsafe { libc::killpg(group as i32, libc::SIGKILL) };
    reaper.join().unwrap().unwrap();
    assert!(!alive, "a member outlived the sweep");
    assert!(left.is_empty(), "the row stayed after the group was gone");
}

#[tokio::test]
async fn a_stubborn_updater_is_forced_down_and_confirmed_gone_before_its_row_goes() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
    let mut child = Command::new("sh")
        .args(["-c", "trap '' TERM HUP; while :; do sleep 1; done"])
        .process_group(0)
        .spawn()
        .unwrap();
    let group = child.id();

    std::thread::sleep(std::time::Duration::from_millis(300));

    let marker = read_start_marker(group).unwrap().unwrap();
    let key = update_key(Harness::Codex);

    store
        .write(move |tx| record_shared(tx, &key, group, &marker))
        .await
        .unwrap();

    let reaper = std::thread::spawn(move || child.wait());

    stop_leftover_processes(&store).await.unwrap();
    reaper.join().unwrap().unwrap();

    assert!(interrupted_updates(&store).await.unwrap().is_empty());
    assert!(!crate::process::stop::group_alive(group as i32).unwrap());
}
