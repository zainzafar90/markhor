use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command, down, rig};
use crate::chat::chat_open::open;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::Pairing;
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::session::session_unpair_tests::fresh_pairing;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

/* the vault save runs after the wipe and before the new pairing is live */
struct Racing {
    during: Mutex<Option<Box<dyn Fn() + Send>>>,
}

impl CredentialVault for Racing {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        if let Some(act) = self.during.lock().unwrap().take() {
            act();
        }

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        Ok(())
    }
}

fn claim_session(vault: Arc<Racing>, dir: &tempfile::TempDir) -> Arc<Session> {
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault, options).unwrap();
    let pairing = Pairing::new(ORIGIN.into(), Some("tok".into()));

    session.install(Some(Arc::new(Transport::Stub(Stub::new(|_, _| down())))));
    session.outbox.open_for(&pairing.pairing_id);

    {
        let mut state = session.lock();

        state.pairing = Some(pairing);
        state.connection = ConnectionState::Connected;
    }

    session
}

/* a chat opened inside the claim sees the new generation, so only the outbox can refuse it */
#[tokio::test(start_paused = true)]
async fn a_chat_opened_during_the_claim_cannot_save_under_the_old_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Racing {
        during: Mutex::new(None),
    });
    let session = claim_session(vault.clone(), &dir);
    let outcome: Arc<Mutex<Option<Result<(), CoreError>>>> = Arc::default();
    let (writer, opener) = (Arc::clone(&outcome), Arc::clone(&session));

    *vault.during.lock().unwrap() = Some(Box::new(move || {
        let late = open(Arc::clone(&opener), CHAT).unwrap();

        *writer.lock().unwrap() = Some(late.queue_pending(command("opened during")));
    }));

    let (pairing, http) = fresh_pairing();

    session.adopt(&pairing, http).unwrap();

    let raced = outcome.lock().unwrap().take().unwrap();
    let kept = session.outbox.pending(ORIGIN).unwrap();

    assert!(matches!(raced, Err(CoreError::Unpaired)), "{raced:?}");
    assert!(
        kept.is_empty(),
        "nothing is saved under a pairing that ended"
    );
}

#[tokio::test(start_paused = true)]
async fn a_send_after_the_claim_lands_under_the_pairing_that_is_current() {
    let rig = rig(|_, _| down());
    let (pairing, http) = fresh_pairing();

    rig.session.adopt(&pairing, http).unwrap();

    let ctx = open(Arc::clone(&rig.session), CHAT).unwrap();

    ctx.queue_pending(command("after")).unwrap();

    let current = rig
        .session
        .lock()
        .pairing
        .as_ref()
        .unwrap()
        .pairing_id
        .clone();
    let shown = rig.session.outbox.shown(ORIGIN, &current).unwrap();

    assert_eq!(shown.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_send_racing_the_claim_is_refused_not_stranded() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Racing {
        during: Mutex::new(None),
    });
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();

    session.install(Some(Arc::new(Transport::Stub(Stub::new(|_, _| down())))));
    let pairing = Pairing::new(ORIGIN.into(), Some("tok".into()));

    session.outbox.open_for(&pairing.pairing_id);

    {
        let mut state = session.lock();

        state.pairing = Some(pairing);
        state.connection = ConnectionState::Connected;
    }

    let ctx = open(Arc::clone(&session), CHAT).unwrap();
    let outcome: Arc<Mutex<Option<Result<(), CoreError>>>> = Arc::default();
    let (writer, sender) = (Arc::clone(&outcome), Arc::clone(&ctx));

    *vault.during.lock().unwrap() = Some(Box::new(move || {
        *writer.lock().unwrap() = Some(sender.queue_pending(command("racing")));
    }));

    let (pairing, http) = fresh_pairing();

    session.adopt(&pairing, http).unwrap();

    let raced = outcome.lock().unwrap().take().unwrap();

    assert!(matches!(raced, Err(CoreError::Unpaired)), "{raced:?}");
    assert!(
        session.outbox.pending(ORIGIN).unwrap().is_empty(),
        "nothing was saved under the old pairing"
    );
}
