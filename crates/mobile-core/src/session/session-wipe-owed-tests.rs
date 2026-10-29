use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::Pairing;
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;

struct Flaky {
    fails: Arc<AtomicBool>,
    cleared: Mutex<u32>,
}

impl CredentialVault for Flaky {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        if self.fails.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        *self.cleared.lock().unwrap() += 1;

        Ok(())
    }
}

fn session(dir: &std::path::Path, vault: Arc<Flaky>) -> Arc<Session> {
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault, options).unwrap();

    session.lock().pairing = Some(Pairing {
        origin: "https://phone.test".into(),
        token: Some("t".into()),
    });

    session
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_401_wipe_is_owed_on_disk_and_paid_when_storage_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let fails = Arc::new(AtomicBool::new(true));
    let vault = Arc::new(Flaky {
        fails: fails.clone(),
        cleared: Mutex::new(0),
    });
    let session = session(dir.path(), vault.clone());
    let epoch = session.lock().epoch;

    assert!(session.unpaired_if(epoch));

    for _ in 0..100 {
        if session.wipe_owed() {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    assert!(dir.path().join("wipe-owed.json").exists());

    let restarted = super::Session::new(
        Handle::current(),
        Notifier::new(Arc::new(Quiet), Handle::current()).unwrap(),
        vault.clone(),
        Options {
            user_agent: "test".into(),
            cache_dir: dir.path().to_str().unwrap().into(),
            allow_loopback_http: false,
        },
    )
    .unwrap();

    assert!(restarted.wipe_owed());
    assert!(restarted.settle_owed_wipe().is_err());

    fails.store(false, Ordering::SeqCst);
    restarted.settle_owed_wipe().unwrap();

    assert!(!restarted.wipe_owed());
    assert!(!dir.path().join("wipe-owed.json").exists());
    assert_eq!(*vault.cleared.lock().unwrap(), 1);
}
