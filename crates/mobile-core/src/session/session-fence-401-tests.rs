use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::runtime::Handle;

use super::session_core::{Options, Session};
use super::session_events::LiveEvents;
use super::session_pinned::Pinned;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::ffi::ffi_traits::{ClientListener, CredentialVault, VaultError};
use crate::stream::stream_source::StreamEvents;
use crate::wire::wire_result::Failure;

struct Quiet;

impl ClientListener for Quiet {
    fn on_change(&self, _scope: ChangeScope) {}
}

#[derive(Default)]
struct Vault(Mutex<Option<String>>);

impl CredentialVault for Vault {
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

fn dirty_cache(session: &Session, dir: &std::path::Path) -> std::path::PathBuf {
    use crate::cache::cache_snapshot::Snapshot;

    let epoch = session.lock().epoch;
    let snapshot = Snapshot {
        origin: "https://new.test".into(),
        chats: Vec::new(),
        projects: std::collections::HashMap::new(),
    };

    session.cache.begin(epoch);
    session.cache.save(epoch, 1, &snapshot).unwrap();

    dir.join("inbox-cache.json")
}

fn repaired(old_epoch: &mut u64) -> (Arc<Session>, Arc<Vault>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Vault(Mutex::new(Some("new-record".into()))));
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();

    *old_epoch = session.lock().epoch;
    session.enter_demo().unwrap();
    *vault.0.lock().unwrap() = session
        .lock()
        .pairing
        .as_ref()
        .and_then(|each| crate::pair::pair_record::encode(Some(each)).ok());

    (session, vault, dir)
}

async fn settle() {
    tokio::time::sleep(Duration::from_millis(150)).await;
}

#[tokio::test]
async fn an_old_pairings_401_on_the_request_path_leaves_the_new_vault_and_cache_alone() {
    let mut old_epoch = 0;
    let (session, vault, dir) = repaired(&mut old_epoch);
    let cache_file = dirty_cache(&session, dir.path());
    let old = Pinned {
        transport: session.transport().unwrap().transport,
        epoch: old_epoch,
    };

    let late = session.guard(&old, Err::<(), _>(Failure::Unauthorized));

    settle().await;

    assert!(matches!(late, Err(CoreError::Offline { .. })));
    assert!(vault.0.lock().unwrap().is_some());
    assert!(cache_file.exists());
    assert_eq!(session.lock().connection, ConnectionState::Connected);
}

#[tokio::test]
async fn an_old_pairings_401_on_the_stream_path_leaves_the_new_vault_and_cache_alone() {
    let mut old_epoch = 0;
    let (session, vault, dir) = repaired(&mut old_epoch);
    let cache_file = dirty_cache(&session, dir.path());

    LiveEvents(session.clone(), old_epoch).on_unauthorized();
    settle().await;

    assert!(vault.0.lock().unwrap().is_some());
    assert!(cache_file.exists());
    assert_eq!(session.lock().connection, ConnectionState::Connected);
}

#[tokio::test]
async fn the_current_pairings_401_on_the_stream_path_wipes_vault_and_cache() {
    let mut old_epoch = 0;
    let (session, vault, dir) = repaired(&mut old_epoch);
    let cache_file = dirty_cache(&session, dir.path());
    let current = session.lock().epoch;

    LiveEvents(session.clone(), current).on_unauthorized();
    settle().await;

    assert!(vault.0.lock().unwrap().is_none());
    assert!(!cache_file.exists());
    assert_eq!(session.lock().connection, ConnectionState::Unpaired);
}

#[tokio::test]
async fn unpairing_is_decided_inside_one_critical_section() {
    let mut old_epoch = 0;
    let (session, _vault, _dir) = repaired(&mut old_epoch);
    let current = session.lock().epoch;

    assert!(!session.unpaired_if(old_epoch));
    assert_eq!(session.lock().connection, ConnectionState::Connected);
    assert!(session.unpaired_if(current));
    assert!(!session.unpaired_if(current), "the generation moved on");
}

#[tokio::test]
async fn an_ok_answer_from_an_old_pairing_is_refused_before_any_publish() {
    let mut old_epoch = 0;
    let (session, _vault, _dir) = repaired(&mut old_epoch);
    let old = Pinned {
        transport: session.transport().unwrap().transport,
        epoch: old_epoch,
    };

    assert!(session.lock().agents.is_empty());
    assert!(matches!(
        session.guard(&old, Ok(())),
        Err(CoreError::Offline { .. })
    ));
}
