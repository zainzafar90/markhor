use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::fleet::fleet_kit::{FlakyVault, OneFlaky, config};
use crate::fleet::fleet_slot::{PRIMARY, read_record};
use crate::pair::pair_record::Pairing;
use crate::session::session_check_kit::save_pairing;
use crate::session::session_dispatch_kit::Quiet;

fn flaky_fleet(dir: &tempfile::TempDir) -> (Arc<FlakyVault>, Arc<MarkhorFleet>) {
    let flaky = Arc::new(FlakyVault::default());
    let pairing = Pairing::new("https://mac.test".to_owned(), Some("token".to_owned()));

    save_pairing(&flaky.inner, &pairing);

    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky.clone())),
        Arc::new(Quiet),
    )
    .unwrap();

    (flaky, fleet)
}

#[tokio::test]
async fn a_busy_keychain_later_does_not_unpair_a_server() {
    let dir = tempfile::tempdir().unwrap();
    let (flaky, fleet) = flaky_fleet(&dir);

    fleet.inner.note_slot(PRIMARY);

    let saved = read_record(dir.path().to_str().unwrap());

    flaky.busy.store(true, Ordering::SeqCst);
    fleet.inner.note_slot(PRIMARY);

    assert_eq!(fleet.servers().len(), 1);
    assert_eq!(read_record(dir.path().to_str().unwrap()), saved);
}

#[tokio::test]
async fn a_busy_keychain_at_launch_keeps_the_server() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(FlakyVault::default());

    flaky.busy.store(true, Ordering::SeqCst);

    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky)),
        Arc::new(Quiet),
    )
    .unwrap();

    assert_eq!(fleet.servers().len(), 1);
}

#[tokio::test]
async fn a_busy_keychain_fails_the_background_check_for_a_retry() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(FlakyVault::default());

    flaky.busy.store(true, Ordering::SeqCst);

    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky)),
        Arc::new(Quiet),
    )
    .unwrap();
    let error = fleet.background_check().await.unwrap_err();

    assert!(!matches!(error, CoreError::Unpaired));
}
