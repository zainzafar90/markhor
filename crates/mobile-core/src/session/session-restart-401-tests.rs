use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;

const TOKEN: &str = "secret-token-401";

#[derive(Default)]
struct Vault {
    record: Mutex<Option<String>>,
    clear_fails: AtomicBool,
    save_fails: AtomicBool,
}

impl CredentialVault for Vault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.record.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        if self.save_fails.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        *self.record.lock().unwrap() = Some(record);

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        if self.clear_fails.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        *self.record.lock().unwrap() = None;

        Ok(())
    }
}

fn start(dir: &Path, vault: &Arc<Vault>) -> Arc<Session> {
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();

    Session::new(Handle::current(), notifier, vault.clone(), options).unwrap()
}

fn paired(dir: &Path, vault: &Arc<Vault>) -> Arc<Session> {
    let pairing = Pairing::new("https://phone.test".into(), Some(TOKEN.into()));

    *vault.record.lock().unwrap() = Some(encode(Some(&pairing)).unwrap());

    let session = start(dir, vault);

    session.lock().pairing = Some(pairing);

    session
}

fn holds_token(vault: &Vault) -> bool {
    vault
        .record
        .lock()
        .unwrap()
        .as_deref()
        .is_some_and(|saved| saved.contains(TOKEN))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_401_overwrites_the_token_when_the_marker_and_the_clear_both_fail() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Vault::default());
    let session = paired(dir.path(), &vault);
    let epoch = session.lock().epoch;

    vault.clear_fails.store(true, Ordering::SeqCst);
    /* no marker can be written in a read-only folder */
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555)).unwrap();

    assert!(session.unpaired_if(epoch));
    assert!(!holds_token(&vault), "the token did not survive the 401");

    let restarted = start(dir.path(), &vault);

    assert!(restarted.load_pairing().unwrap().is_none());
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restart_never_adopts_a_token_whose_wipe_is_still_owed() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Vault::default());
    let session = paired(dir.path(), &vault);
    let epoch = session.lock().epoch;

    vault.clear_fails.store(true, Ordering::SeqCst);
    vault.save_fails.store(true, Ordering::SeqCst);

    assert!(session.unpaired_if(epoch));
    assert!(holds_token(&vault), "the vault could not be touched");

    let restarted = start(dir.path(), &vault);
    let refused = restarted.load_pairing();

    assert!(
        matches!(refused, Err(CoreError::Storage { .. })),
        "{refused:?}"
    );

    vault.clear_fails.store(false, Ordering::SeqCst);
    vault.save_fails.store(false, Ordering::SeqCst);

    assert!(restarted.load_pairing().unwrap().is_none());
    assert!(!holds_token(&vault));
    assert!(!dir.path().join("wipe-owed.json").exists());
}

/* nothing can be written: the record reloads after a kill, and the next 401 wipes it again */
#[tokio::test(flavor = "multi_thread")]
async fn a_401_when_every_write_fails_is_repeated_by_the_next_401_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Vault::default());
    let session = paired(dir.path(), &vault);
    let epoch = session.lock().epoch;

    vault.clear_fails.store(true, Ordering::SeqCst);
    vault.save_fails.store(true, Ordering::SeqCst);
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555)).unwrap();

    assert!(session.unpaired_if(epoch));
    assert!(
        session.load_pairing().is_err(),
        "this process never reloads it"
    );
    assert!(holds_token(&vault), "the vault could not be touched");

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    vault.clear_fails.store(false, Ordering::SeqCst);
    vault.save_fails.store(false, Ordering::SeqCst);

    let restarted = start(dir.path(), &vault);
    let reloaded = restarted.load_pairing().unwrap().unwrap();

    restarted.lock().pairing = Some(reloaded);

    let again = restarted.lock().epoch;

    assert!(restarted.unpaired_if(again));
    assert!(!holds_token(&vault), "the second 401 removed it");
}
