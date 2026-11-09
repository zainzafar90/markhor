use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::cache::cache_outbox_record::StoredSend;
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command};
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::wire::wire_http::{HttpTransport, build_client};

#[derive(Default)]
struct Flaky {
    record: Mutex<Option<String>>,
    busy: AtomicBool,
    /* loads that still succeed before it turns busy */
    allowed: AtomicUsize,
    limited: AtomicBool,
}

impl CredentialVault for Flaky {
    fn load(&self) -> Result<Option<String>, VaultError> {
        /* try_update needs rust 1.95 */
        #[allow(deprecated)]
        let spent = self.limited.load(Ordering::SeqCst)
            && self
                .allowed
                .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
                .is_err();

        if spent || self.busy.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        Ok(self.record.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        *self.record.lock().unwrap() = Some(record);

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.record.lock().unwrap() = None;

        Ok(())
    }
}

#[tokio::test(start_paused = true)]
async fn a_busy_vault_during_adoption_keeps_the_held_sends() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Flaky::default());
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();
    let old = Pairing::new(ORIGIN.into(), Some("old".into()));

    *vault.record.lock().unwrap() = Some(encode(Some(&old)).unwrap());
    session.lock().pairing = Some(old.clone());
    session.outbox.open_for(&old.pairing_id);

    let (generation, id) = session.outbox.admission().unwrap();
    let held = StoredSend::new(
        ORIGIN.into(),
        id,
        CHAT.into(),
        command("held text"),
        Vec::new(),
    );

    session.outbox.add(held, generation).unwrap();
    vault.busy.store(true, Ordering::SeqCst);

    let next = Pairing::new("https://other.test".into(), Some("new".into()));
    let http = HttpTransport::new(
        build_client("test").unwrap(),
        next.origin.clone(),
        "new".into(),
    );
    let seen = session.lock().epoch;
    let adopted = session.adopt_from(&next, http, seen, None, false);

    vault.busy.store(false, Ordering::SeqCst);

    assert!(adopted.is_err());
    assert_eq!(
        session.outbox.shown(ORIGIN, &old.pairing_id).unwrap().len(),
        1
    );
}

#[tokio::test(start_paused = true)]
async fn a_vault_that_turns_busy_on_the_second_read_keeps_the_held_sends() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Flaky::default());
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();
    let old = Pairing::new(ORIGIN.into(), Some("old".into()));

    *vault.record.lock().unwrap() = Some(encode(Some(&old)).unwrap());
    session.lock().pairing = Some(old.clone());
    session.outbox.open_for(&old.pairing_id);

    let (generation, id) = session.outbox.admission().unwrap();
    let held = StoredSend::new(ORIGIN.into(), id, CHAT.into(), command("held"), Vec::new());

    session.outbox.add(held, generation).unwrap();

    let next = Pairing::new("https://other.test".into(), Some("new".into()));
    let http = HttpTransport::new(
        build_client("test").unwrap(),
        next.origin.clone(),
        "new".into(),
    );
    let seen = session.lock().epoch;

    vault.allowed.store(1, Ordering::SeqCst);
    vault.limited.store(true, Ordering::SeqCst);

    let adopted = session.adopt_from(&next, http, seen, None, false);

    assert!(adopted.is_err());
    assert_eq!(
        session.outbox.shown(ORIGIN, &old.pairing_id).unwrap().len(),
        1
    );
}
