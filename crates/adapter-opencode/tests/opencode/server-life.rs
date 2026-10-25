use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, SystemTime};

use tokio::sync::mpsc;
use zenro_adapter_opencode::{OpenCodeAdapter, Timeouts};
use zenro_contract::adapter::{Adapter, AdapterEvent, AdapterNote, TurnEndStatus};

use crate::fake_opencode::{collect, ended, fake, fast_timeouts, process_gone, text_of};
use crate::server_idle::checked_after_turn;

pub fn write_wrapper(path: &Path, target: &Path, stamp: SystemTime) {
    let script = format!("#!/bin/sh\nexec \"{}\" \"$@\"\n", target.display());

    std::fs::write(path, script).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
}

#[tokio::test]
async fn a_server_that_stops_answering_fails_the_turn_and_is_replaced() {
    let hung = fake("hang-turn");
    let healthy = fake("text-turn");
    let adapter = hung.adapter(fast_timeouts());

    let mut handle = adapter.start_turn(hung.request()).unwrap();
    let events = collect(&mut handle).await;

    match ended(&events) {
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(error),
        } => assert!(error.contains("stopped answering"), "{error}"),
        other => panic!("expected a failed end: {other:?}"),
    }

    let mut handle = adapter.start_turn(healthy.request()).unwrap();
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Hello there!");
    assert_ne!(hung.logged_pid("pid"), healthy.logged_pid("pid"));
}

#[tokio::test]
async fn an_idle_server_is_stopped_once_no_turn_needs_it() {
    let fake = fake("text-turn");
    let timeouts = Timeouts {
        server_idle: Duration::from_millis(300),
        ..fast_timeouts()
    };
    let (_adapter, mut handle) = fake.start(timeouts, fake.request());

    collect(&mut handle).await;

    assert!(process_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn a_changed_binary_gets_a_new_server_for_the_next_turn() {
    let first = fake("text-turn");
    let second = fake("text-turn");
    let dir = tempfile::TempDir::new().unwrap();
    let wrapper = dir.path().join("opencode");
    let old = SystemTime::now() - Duration::from_secs(3600);

    write_wrapper(&wrapper, &first.binary, old);

    let adapter = OpenCodeAdapter::new(Some(wrapper.clone()), fast_timeouts());
    let mut handle = adapter.start_turn(first.request()).unwrap();

    collect(&mut handle).await;
    checked_after_turn(&first, 1).await;
    write_wrapper(&wrapper, &first.binary, SystemTime::now());

    let mut handle = adapter.start_turn(second.request()).unwrap();
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Hello there!");
    assert_ne!(first.logged_pid("pid"), second.logged_pid("pid"));
}

#[tokio::test]
async fn every_spawned_server_is_reported_as_a_shared_process() {
    let dying = fake("silent-turn");
    let healthy = fake("text-turn");
    let adapter = dying.adapter(fast_timeouts());
    let (notes, mut noted) = mpsc::channel(8);

    adapter.attach_notes(notes);

    for fake in [&dying, &healthy, &healthy] {
        collect(&mut adapter.start_turn(fake.request()).unwrap()).await;
    }

    for fake in [&dying, &healthy] {
        let process_group = u32::try_from(fake.logged_pid("pid")).unwrap();

        assert_eq!(
            noted.try_recv(),
            Ok(AdapterNote::SharedProcess { process_group })
        );
    }

    assert!(
        noted.try_recv().is_err(),
        "a reused server is not reported again"
    );
}
