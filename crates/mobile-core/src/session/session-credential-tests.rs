use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use tokio::sync::Notify;

use crate::cache::cache_snapshot::Snapshot;
use crate::chat::chat_delivery_kit::ORIGIN;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::session::session_pairing_kit::{Gate, old_pairing, session_with};
use crate::session::session_unpair_tests::fresh_pairing;

const PAIRED: &str = r#"{"environment_id":"00000000-0000-4000-8000-000000000001","device_id":"phone","token":"claimed"}"#;

#[tokio::test]
async fn a_late_401_for_an_old_credential_wipes_nothing_and_the_current_one_does() {
    let dir = tempfile::tempdir().unwrap();
    let paired = old_pairing();
    let vault = Gate::holding(&paired);
    let background = session_with(&vault, &dir, Some(paired.clone()));
    let foreground = session_with(&vault, &dir, Some(paired));
    let (next, http) = fresh_pairing();

    foreground.adopt(&next, http).unwrap();

    let late = background.lock().epoch;

    assert!(!background.unpaired_if(late), "an old credential's 401");
    assert_eq!(vault.token().as_deref(), Some("new"));
    assert!(background.lock().pairing.is_some());

    let current = foreground.lock().epoch;

    assert!(foreground.unpaired_if(current), "the current credential's");
    assert_eq!(vault.token(), None);
}

#[tokio::test]
async fn a_claim_that_found_an_older_credential_leaves_the_newer_pairing_alone() {
    let dir = tempfile::tempdir().unwrap();
    let paired = old_pairing();
    let vault = Gate::holding(&paired);
    let slow = session_with(&vault, &dir, Some(paired.clone()));
    let quick = session_with(&vault, &dir, Some(paired));
    let (seen, found) = (slow.lock().epoch, slow.vault_credential());
    let (next, http) = fresh_pairing();

    quick.adopt(&next, http).unwrap();

    let newer = quick.vault_credential();
    let (late, http) = fresh_pairing();

    assert!(
        slow.adopt_from(&late, http, seen, found.as_deref(), false)
            .is_err()
    );
    assert_eq!(quick.vault_credential(), newer);
}

struct Busy;

impl CredentialVault for Busy {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Err(VaultError::Transient {
            reason: "locked".into(),
        })
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        Ok(())
    }
}

#[tokio::test]
async fn a_vault_that_cannot_be_read_never_permits_a_wipe() {
    let dir = tempfile::tempdir().unwrap();
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, Arc::new(Busy), options).unwrap();

    session.lock().pairing = Some(old_pairing());

    let epoch = session.lock().epoch;

    assert!(!session.unpaired_if(epoch));
    assert!(session.lock().pairing.is_some());
}

/* answers the pairing claim once released */
async fn claim_server() -> (String, Arc<Notify>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let release = Arc::new(Notify::new());
    let gate = Arc::clone(&release);

    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let gate = Arc::clone(&gate);

            tokio::spawn(async move {
                let mut buffer = [0u8; 4096];
                let _ = socket.read(&mut buffer).await;

                gate.notified().await;

                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{PAIRED}",
                    PAIRED.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });

    (origin, release)
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unpair_during_the_claim_request_is_not_undone_by_its_response() {
    let (origin, release) = claim_server().await;
    let dir = tempfile::tempdir().unwrap();
    let vault = Gate::holding(&old_pairing());
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: true,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();
    let claiming = Arc::clone(&session);
    let link = format!("{origin}/#pair=abc");
    let claim = tokio::spawn(async move { claiming.claim(&link).await });

    tokio::time::sleep(Duration::from_millis(300)).await;
    session.forget().unwrap();
    release.notify_one();

    assert!(claim.await.unwrap().is_err(), "the claim is stale");
    assert!(session.lock().pairing.is_none());
    assert_eq!(vault.token(), None);
}

fn painted_cache(session: &Session) {
    let epoch = session.lock().epoch;
    let snapshot = Snapshot {
        origin: ORIGIN.into(),
        chats: Vec::new(),
        projects: std::collections::HashMap::new(),
    };

    session.cache.begin(epoch);
    session.cache.save(epoch, 1, &snapshot).unwrap();
}

#[tokio::test]
async fn a_resume_step_of_an_ended_epoch_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paired = old_pairing();
    let session = session_with(&Gate::holding(&paired), &dir, Some(paired));

    painted_cache(&session);

    let ended = session.lock().epoch;

    session.lock().begin_generation(None);
    session.lock().connection = ConnectionState::Offline;
    session.paint_cache_if(ended);
    session.set_connection_if(Some(ended), ConnectionState::Connecting);
    session.start_stream_if(false, ended);
    session.note_return_if(ended);

    let state = session.lock();

    assert!(!state.updating, "no stale paint");
    assert_eq!(state.connection, ConnectionState::Offline);
    assert!(state.stream.is_none(), "no stale stream");
}
