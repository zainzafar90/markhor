use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use tokio::runtime::Handle;

use crate::chat::chat_delivery_kit::{ORIGIN, down};
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::pair::pair_record::{Pairing, decode, encode};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

type Hook = Box<dyn FnOnce() + Send>;

/* a memory vault whose next load first runs a hook, then answers with what it read before */
#[derive(Default)]
pub(crate) struct Gate {
    pub(crate) record: Mutex<Option<String>>,
    pub(crate) on_load: Mutex<Option<Hook>>,
}

impl CredentialVault for Gate {
    fn load(&self) -> Result<Option<String>, VaultError> {
        let seen = self
            .record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let hook = self
            .on_load
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();

        if let Some(hook) = hook {
            hook();
        }

        Ok(seen)
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        *self.record.lock().unwrap_or_else(PoisonError::into_inner) = Some(record);

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.record.lock().unwrap_or_else(PoisonError::into_inner) = None;

        Ok(())
    }
}

impl Gate {
    pub(crate) fn holding(pairing: &Pairing) -> Arc<Self> {
        let gate = Self::default();

        *gate.record.lock().unwrap_or_else(PoisonError::into_inner) = encode(Some(pairing)).ok();

        Arc::new(gate)
    }

    /* the token the vault would hand to the next launch */
    pub(crate) fn token(&self) -> Option<String> {
        let record = self
            .record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()?;

        decode(&record).ok().flatten().and_then(|each| each.token)
    }

    pub(crate) fn pairing_id(&self) -> Option<String> {
        let record = self
            .record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()?;

        decode(&record).ok().flatten().map(|each| each.pairing_id)
    }
}

pub(crate) fn session_with(
    vault: &Arc<Gate>,
    dir: &tempfile::TempDir,
    paired: Option<Pairing>,
) -> Arc<Session> {
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap_or_default().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();

    if let Some(pairing) = paired {
        session.install(Some(Arc::new(Transport::Stub(Stub::new(|_, _| down())))));
        session.outbox.open_for(&pairing.pairing_id);

        let mut state = session.lock();

        state.pairing = Some(pairing);
        state.connection = ConnectionState::Connected;
    }

    session
}

pub(crate) fn old_pairing() -> Pairing {
    Pairing::new(ORIGIN.into(), Some("old".into()))
}

/* work started on its own thread from inside a hook; does the hook see it finish? */
pub(crate) struct Overlap {
    pub(crate) finished_inside: Arc<Mutex<Option<bool>>>,
    pub(crate) thread: Arc<Mutex<Option<JoinHandle<()>>>>,
}

const GRACE: Duration = Duration::from_millis(300);

impl Overlap {
    /* the hook waits a grace period: finished inside means nothing serialized the work */
    pub(crate) fn hook(&self, work: impl FnOnce() + Send + 'static) -> Hook {
        let (finished, thread) = (self.finished_inside.clone(), self.thread.clone());

        Box::new(move || {
            let (done, wait): (Sender<()>, _) = channel();
            let handle = std::thread::spawn(move || {
                work();
                let _ = done.send(());
            });
            let inside = wait.recv_timeout(GRACE).is_ok();

            *finished.lock().unwrap_or_else(PoisonError::into_inner) = Some(inside);
            *thread.lock().unwrap_or_else(PoisonError::into_inner) = Some(handle);
        })
    }

    pub(crate) fn new() -> Self {
        Self {
            finished_inside: Arc::default(),
            thread: Arc::default(),
        }
    }

    pub(crate) fn join(&self) -> bool {
        let handle = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();

        handle.is_some_and(|each| each.join().is_ok())
    }
}
