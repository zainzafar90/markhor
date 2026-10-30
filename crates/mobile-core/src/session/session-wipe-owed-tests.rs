use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::Pairing;
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::wire::wire_http::{HttpTransport, build_client};

struct Flaky {
    fails: Arc<AtomicBool>,
    dir: PathBuf,
    cleared: Mutex<u32>,
    saved: Mutex<u32>,
    marker_seen_by_clear: AtomicBool,
    held: Option<String>,
}

impl CredentialVault for Flaky {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.held.clone())
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        if self.fails.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        *self.saved.lock().unwrap() += 1;

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        if self.dir.join("wipe-owed.json").exists() {
            self.marker_seen_by_clear.store(true, Ordering::SeqCst);
        }

        if self.fails.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        *self.cleared.lock().unwrap() += 1;

        Ok(())
    }
}

fn setup(dir: &std::path::Path, failing: bool) -> (Arc<Session>, Arc<Flaky>) {
    let pairing = Pairing::new("https://phone.test".into(), Some("t".into()));
    let vault = Arc::new(Flaky {
        held: crate::pair::pair_record::encode(Some(&pairing)).ok(),
        fails: Arc::new(AtomicBool::new(failing)),
        dir: dir.to_path_buf(),
        cleared: Mutex::new(0),
        saved: Mutex::new(0),
        marker_seen_by_clear: AtomicBool::new(false),
    });
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();

    session.lock().pairing = Some(pairing);

    (session, vault)
}

fn pairing() -> (Pairing, HttpTransport) {
    let pairing = Pairing::new("https://new.test".into(), Some("new".into()));
    let http = HttpTransport::new(
        build_client("t").unwrap(),
        pairing.origin.clone(),
        "new".into(),
    );

    (pairing, http)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_401_wipe_failure_blocks_the_next_claim_until_the_wipe_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let (session, vault) = setup(dir.path(), true);
    let epoch = session.lock().epoch;

    assert!(session.unpaired_if(epoch));
    assert!(dir.path().join("wipe-owed.json").exists());

    let claim = session.claim("https://new.test/#pair=abc").await;

    assert!(matches!(claim, Err(CoreError::Storage { .. })));
    assert!(claim.unwrap_err().to_string().contains("previous pairing"));

    let (new, http) = pairing();

    assert!(session.adopt(&new, http).is_err());
    assert_eq!(*vault.saved.lock().unwrap(), 0);
    assert!(session.lock().pairing.is_none());

    vault.fails.store(false, Ordering::SeqCst);

    let (new, http) = pairing();

    session.adopt(&new, http).unwrap();

    assert!(!dir.path().join("wipe-owed.json").exists());
    assert_eq!(*vault.saved.lock().unwrap(), 1);
    assert!(session.lock().pairing.is_some());

    /* the new pairing is never wiped by the old obligation */
    let cleared = *vault.cleared.lock().unwrap();

    session.settle_owed_wipe().unwrap();
    assert_eq!(*vault.cleared.lock().unwrap(), cleared);
    assert!(session.lock().pairing.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_owed_wipe_is_on_disk_before_the_first_wipe_step() {
    let dir = tempfile::tempdir().unwrap();
    let (session, vault) = setup(dir.path(), false);

    session.forget().unwrap();

    assert!(vault.marker_seen_by_clear.load(Ordering::SeqCst));
    assert!(!dir.path().join("wipe-owed.json").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_wipe_marker_fails_closed() {
    let dir = tempfile::tempdir().unwrap();
    let (session, vault) = setup(dir.path(), true);

    std::fs::write(dir.path().join("wipe-owed.json"), "[broken").unwrap();

    assert!(session.wipe_owed());
    assert!(session.settle_owed_wipe().is_err());
    assert!(dir.path().join("wipe-owed.json").exists());

    vault.fails.store(false, Ordering::SeqCst);
    session.settle_owed_wipe().unwrap();

    assert!(!session.wipe_owed());
    assert_eq!(*vault.cleared.lock().unwrap(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restart_pays_the_wipe_a_failed_401_left_behind() {
    let dir = tempfile::tempdir().unwrap();
    let (first, _) = setup(dir.path(), true);
    let epoch = first.lock().epoch;

    assert!(first.unpaired_if(epoch));

    let (restarted, vault) = setup(dir.path(), false);

    restarted.settle_owed_wipe().unwrap();

    assert!(!dir.path().join("wipe-owed.json").exists());
    assert_eq!(*vault.cleared.lock().unwrap(), 1);
}
