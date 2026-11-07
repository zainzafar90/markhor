use std::path::Path;
use std::sync::{Arc, Mutex};

use markhor_contract::reply::EnvironmentInfo;
use tokio::runtime::Handle;

use crate::cache::cache_outbox_record::StoredSend;
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command};
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::wire::wire_http::{HttpTransport, build_client};

const MOVED: &str = "https://moved.test";

#[derive(Default)]
struct Disk(Mutex<Option<String>>);

impl CredentialVault for Disk {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = Some(record);

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = None;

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

fn holding_a_send(dir: &Path, disk: &Arc<Disk>) -> Arc<Session> {
    let session = launch(dir, disk);
    let pairing = Pairing::new(ORIGIN.into(), Some("old".into()));

    *disk.0.lock().unwrap() = Some(encode(Some(&pairing)).unwrap());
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

    session
}

fn move_to(session: &Arc<Session>, origin: &str, same_server: bool) -> Pairing {
    let next = Pairing::new(origin.to_owned(), Some("new".into()));
    let http = HttpTransport::new(
        build_client("test").unwrap(),
        origin.to_owned(),
        "new".into(),
    );
    let seen = session.lock().epoch;
    let found = session.vault_credential();

    session
        .adopt_from(&next, http, seen, found.as_deref(), same_server)
        .unwrap();

    session.lock().pairing.clone().unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_same_server_at_a_new_address_keeps_unsent_messages() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let session = holding_a_send(dir.path(), &disk);
    let pairing = move_to(&session, MOVED, true);

    let kept = session.outbox.shown(MOVED, &pairing.pairing_id).unwrap();

    assert_eq!(kept.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_different_server_at_a_new_address_still_wipes() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let session = holding_a_send(dir.path(), &disk);
    let pairing = move_to(&session, MOVED, false);

    assert!(
        session
            .outbox
            .shown(MOVED, &pairing.pairing_id)
            .unwrap()
            .is_empty()
    );
    assert!(session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_crash_before_the_new_address_reached_the_sends_is_healed_on_launch() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let session = holding_a_send(dir.path(), &disk);
    let mut pairing = session.lock().pairing.clone().unwrap();

    drop(session);
    MOVED.clone_into(&mut pairing.origin);
    *disk.0.lock().unwrap() = Some(encode(Some(&pairing)).unwrap());

    let relaunched = launch(dir.path(), &disk);

    relaunched.ensure_transport().unwrap();

    let kept = relaunched.outbox.shown(MOVED, &pairing.pairing_id);

    assert_eq!(kept.unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn machine_name_is_kept_from_the_environment_reply() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let session = launch(dir.path(), &disk);
    let info: EnvironmentInfo = serde_json::from_value(serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1,
        "seq": 0,
        "harnesses": [],
        "machine_name": "VPS",
    }))
    .unwrap();

    let epoch = session.lock().epoch;

    assert!(session.note_environment(&info, epoch));

    let (id, name) = session.server_identity();

    assert_eq!(id.as_deref(), Some("01920000-0000-7000-8000-000000000001"));
    assert_eq!(name.as_deref(), Some("VPS"));
}

#[test]
fn an_environment_reply_decodes_with_or_without_a_home_folder() {
    let mut body = serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1,
        "seq": 0,
        "harnesses": ["claude"],
    });
    let without: EnvironmentInfo = serde_json::from_value(body.clone()).unwrap();

    body["home_dir"] = serde_json::json!("/home/z");

    let with: EnvironmentInfo = serde_json::from_value(body).unwrap();

    assert_eq!(without.home_dir, None);
    assert_eq!(with.home_dir.as_deref(), Some("/home/z"));
}

#[tokio::test(start_paused = true)]
async fn a_late_environment_reply_cannot_touch_a_new_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let disk = Arc::new(Disk::default());
    let session = launch(dir.path(), &disk);
    let info: EnvironmentInfo = serde_json::from_value(serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1,
        "seq": 0,
        "harnesses": ["claude"],
        "machine_name": "Old",
    }))
    .unwrap();
    let stale = session.lock().epoch;

    session.install(None);

    assert!(!session.note_environment(&info, stale));
    assert_eq!(session.server_identity(), (None, None));
    assert!(session.lock().harnesses.is_empty());
}
