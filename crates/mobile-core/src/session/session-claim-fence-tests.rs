use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;

use crate::cache::cache_outbox::Phase;
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command, down, exhaust, rig};
use crate::chat::chat_open::open;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::Pairing;
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::session::session_unpair_tests::{fresh_pairing, with_unsent_data};
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

#[tokio::test(start_paused = true)]
async fn a_same_origin_repair_keeps_unsent_text_held_under_the_new_pairing() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;

    let (pairing, http) = fresh_pairing();
    let new_id = pairing.pairing_id.clone();

    rig.session.adopt(&pairing, http).unwrap();
    exhaust().await;

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert_eq!(kept.len(), 1, "the text survived the re-pair");
    assert_eq!(kept[0].phase, Phase::Held, "and waits for the user");
    assert_eq!(kept[0].pairing_id, new_id);
    assert_eq!(rig.session.outbox.shown(ORIGIN, &new_id).unwrap().len(), 1);
    assert_eq!(rig.session.drafts.get(CHAT), "", "drafts still go");
}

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
    {
        let mut state = session.lock();

        state.pairing = Some(Pairing::new(ORIGIN.into(), Some("tok".into())));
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

#[tokio::test(start_paused = true)]
async fn a_send_admitted_before_the_claim_is_visible_after_it_or_refused() {
    let rig = rig(|_, _| down());
    let generation = rig.session.outbox.generation();
    let (pairing, http) = fresh_pairing();

    rig.session.adopt(&pairing, http).unwrap();

    /* the write was admitted before the claim moved the records */
    let late = rig.ctx.stored(command("late")).unwrap();
    let saved = rig.session.outbox.add(late, generation);

    assert!(matches!(saved, Err(CoreError::Unpaired)), "{saved:?}");
}
