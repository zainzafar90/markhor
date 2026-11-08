use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command};
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::session::session_unpair_tests::fresh_pairing;

#[derive(Default)]
struct Disk {
    record: Mutex<Option<String>>,
    save_fails: AtomicBool,
}

impl CredentialVault for Disk {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.record.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        if self.save_fails.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "killed".into(),
            });
        }

        *self.record.lock().unwrap() = Some(record);

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.record.lock().unwrap() = None;

        Ok(())
    }
}

fn launch(dir: &Path, disk: &Arc<Disk>) -> Arc<Session> {
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();

    Session::new(Handle::current(), notifier, disk.clone(), options).unwrap()
}

fn holding_a_send(dir: &Path, disk: &Arc<Disk>) -> (Arc<Session>, Pairing) {
    let session = launch(dir, disk);
    let pairing = Pairing::new(ORIGIN.into(), Some("old".into()));

    *disk.record.lock().unwrap() = Some(encode(Some(&pairing)).unwrap());
    session.lock().pairing = Some(pairing.clone());
    session.outbox.open_for(&pairing.pairing_id);

    let (generation, id) = session.outbox.admission().unwrap();
    let held = StoredSend::new(
        ORIGIN.into(),
        id,
        CHAT.into(),
        command("held text"),
        Vec::new(),
    );

    session.outbox.add(held, generation).unwrap();

    (session, pairing)
}

fn survivors(session: &Session, pairing: &Pairing) -> usize {
    session
        .outbox
        .shown(ORIGIN, &pairing.pairing_id)
        .unwrap()
        .len()
}

#[tokio::test(start_paused = true)]
async fn a_crash_at_the_pairing_save_leaves_the_old_pairing_with_its_send() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let (session, _) = holding_a_send(dir.path(), &disk);
    let (next, http) = fresh_pairing();

    disk.save_fails.store(true, Ordering::SeqCst);
    assert!(session.adopt(&next, http).is_err());
    drop(session);

    let relaunched = launch(dir.path(), &disk);
    let pairing = relaunched.load_pairing().unwrap().unwrap();

    assert_eq!(
        pairing.token.as_deref(),
        Some("old"),
        "the old pairing is back"
    );
    assert_eq!(survivors(&relaunched, &pairing), 1, "with its held send");
}

#[tokio::test(start_paused = true)]
async fn a_crash_right_after_the_pairing_save_leaves_the_new_pairing_with_the_send() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let (session, _) = holding_a_send(dir.path(), &disk);
    let (next, http) = fresh_pairing();

    session.adopt(&next, http).unwrap();
    drop(session);

    let relaunched = launch(dir.path(), &disk);
    let pairing = relaunched.load_pairing().unwrap().unwrap();

    assert_eq!(pairing.token.as_deref(), Some("new"), "the new pairing");
    assert_eq!(survivors(&relaunched, &pairing), 1, "with the held send");
}

#[tokio::test(start_paused = true)]
async fn a_pairing_the_vault_no_longer_holds_keeps_no_sends() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let (session, _) = holding_a_send(dir.path(), &disk);
    let (next, http) = fresh_pairing();

    *disk.record.lock().unwrap() = None;
    session.adopt(&next, http).unwrap();

    let current = session.lock().pairing.clone().unwrap();

    assert_eq!(survivors(&session, &current), 0, "a wiped send stays gone");
}
