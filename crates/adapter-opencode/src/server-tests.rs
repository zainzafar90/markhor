use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::sync::{oneshot, watch};

use super::{ServerProcess, ServerSlot};
use crate::server_lease::Usage;

const TRUE: &str = "/usr/bin/true";

fn parked(usage: Arc<Usage>) -> (ServerProcess, oneshot::Receiver<()>) {
    let (stop, stopped) = oneshot::channel();
    let (_, exited) = watch::channel(false);
    let (_, ready) = watch::channel(None);

    let process = ServerProcess {
        group: 1,
        ready,
        exited,
        usage,
        binary: None,
        _stop: stop,
    };

    (process, stopped)
}

fn slot_with(process: ServerProcess) -> ServerSlot {
    let slot = ServerSlot::new(Duration::from_secs(1), Duration::from_secs(60));

    *slot.current.lock().unwrap() = Some(process);

    slot
}

#[tokio::test]
async fn a_suspect_server_with_a_live_lease_is_kept_and_new_work_refused() {
    let usage = Arc::new(Usage::default());
    let lease = usage.lease();
    let (process, mut stopped) = parked(usage.clone());
    let slot = slot_with(process);

    usage.mark_hung();

    assert!(slot.ensure(Path::new(TRUE), "/tmp").is_err());
    assert!(
        stopped.try_recv().is_err(),
        "the leased server must not be stopped"
    );

    drop(lease);
}

#[tokio::test]
async fn a_suspect_server_is_replaced_once_its_leases_are_gone() {
    let usage = Arc::new(Usage::default());
    let (process, stopped) = parked(usage.clone());
    let slot = slot_with(process);

    usage.mark_hung();

    assert!(slot.ensure(Path::new(TRUE), "/tmp").is_ok());
    assert!(stopped.await.is_err(), "the old server was dropped");
}

#[tokio::test]
async fn a_probe_clearing_the_suspicion_mid_decision_never_retires_a_leased_server() {
    let usage = Arc::new(Usage::default());
    let _lease = usage.lease();
    let (process, mut stopped) = parked(usage.clone());
    let slot = slot_with(process);

    usage.mark_hung();
    usage.clear_after_read.store(true, Ordering::SeqCst);

    assert!(slot.ensure(Path::new(TRUE), "/tmp").is_err());
    assert!(stopped.try_recv().is_err(), "a leased server was retired");
}

#[test]
fn a_server_that_answers_again_is_no_longer_suspect() {
    let usage = Arc::new(Usage::default());

    usage.mark_hung();
    usage.clear_hung();

    assert!(!usage.hung());
}
