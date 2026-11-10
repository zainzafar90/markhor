use std::sync::Arc;

use crate::dispatch::active_runs::ActiveRuns;
use crate::update::asset::this_asset;
use crate::update::fake_releases::{Signed, failed_install, running, signed_updates, wake};
use crate::update::state::{Refusal, Release};

const CURRENT: &str = "v0.1.0-719-g47275f2d";
const NEWER: &str = "v0.1.0-800-gabcdef12";

#[tokio::test]
async fn an_unsigned_build_shows_the_release_but_never_installs() {
    let (updates, _, _dir) = signed_updates(Some(CURRENT), NEWER, Signed::BuildHasNoKey).await;

    updates.check(false).await;

    let status = updates.status(true);

    assert!(matches!(status.release, Release::Available { .. }));
    assert!(!status.can_install);
    assert_eq!(
        updates.start_install(Arc::new(ActiveRuns::default()), wake(), running()),
        Err(Refusal::Unsigned)
    );
}

#[tokio::test]
async fn a_checksum_file_signed_by_another_key_is_never_installed() {
    if this_asset().is_none() {
        return;
    }

    let (updates, _, dir) = signed_updates(Some(CURRENT), NEWER, Signed::ByAnotherKey).await;
    let message = failed_install(&updates).await;

    assert!(message.contains("not signed"), "{message}");
    assert!(
        !dir.path()
            .join("update")
            .join(this_asset().unwrap_or("none"))
            .exists()
    );
    assert!(!dir.path().join("update/package").exists());
    assert!(!dir.path().join("update/attempt.json").exists());
}
