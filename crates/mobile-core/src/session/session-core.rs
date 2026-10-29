use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::cache::cache_store::CacheStore;
use crate::demo::demo_server::DemoServer;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::ffi::ffi_traits::CredentialVault;
use crate::pair::pair_record::Pairing;
pub use crate::session::session_pinned::{Cursor, Pinned};
use crate::session::session_state::State;
use crate::wire::wire_http::build_client;
use crate::wire::wire_result::{ApiResult, into_core};
use crate::wire::wire_scrub::scrub;
use crate::wire::wire_transport::Transport;

pub const DEMO_ORIGIN: &str = "https://demo.zenro.test";

pub struct Options {
    pub user_agent: String,
    pub cache_dir: String,
    pub allow_loopback_http: bool,
}

pub struct Session {
    pub(crate) state: Mutex<State>,
    pub(crate) notifier: Notifier,
    pub(crate) handle: Handle,
    pub(crate) vault: Option<Arc<dyn CredentialVault>>,
    pub(crate) vault_gate: Arc<Mutex<()>>,
    pub(crate) cache: Arc<CacheStore>,
    pub(crate) options: Options,
    pub(crate) refresh_armed: AtomicBool,
    pub(crate) demo: bool,
    pub(crate) client: Option<reqwest::Client>,
    pub(crate) cursor: Mutex<Option<Cursor>>,
    pub(crate) stream: Mutex<Option<JoinHandle<()>>>,
    pub(crate) claiming: tokio::sync::Mutex<()>,
}

fn stale() -> CoreError {
    CoreError::Offline {
        reason: "the pairing changed during the request".to_owned(),
    }
}

impl Session {
    fn build(
        handle: Handle,
        notifier: Notifier,
        vault: Option<Arc<dyn CredentialVault>>,
        options: Options,
        client: Option<reqwest::Client>,
    ) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State::new(ConnectionState::Connecting)),
            notifier,
            handle,
            vault,
            vault_gate: Arc::default(),
            cache: Arc::new(CacheStore::new(options.cache_dir.clone())),
            options,
            refresh_armed: AtomicBool::new(false),
            demo: client.is_none(),
            client,
            cursor: Mutex::new(None),
            stream: Mutex::new(None),
            claiming: tokio::sync::Mutex::new(()),
        })
    }

    pub fn new(
        handle: Handle,
        notifier: Notifier,
        vault: Arc<dyn CredentialVault>,
        options: Options,
    ) -> Result<Arc<Self>, CoreError> {
        let client = build_client(&options.user_agent)?;

        Ok(Self::build(
            handle,
            notifier,
            Some(vault),
            options,
            Some(client),
        ))
    }

    pub fn demo(handle: Handle, notifier: Notifier) -> Result<Arc<Self>, CoreError> {
        let options = Options {
            user_agent: "Zenro demo".to_owned(),
            cache_dir: String::new(),
            allow_loopback_http: false,
        };
        let session = Self::build(handle, notifier, None, options, None);

        session.enter_demo()?;

        Ok(session)
    }

    pub fn enter_demo(&self) -> Result<(), CoreError> {
        let transport = Arc::new(Transport::Demo(Box::new(DemoServer::new()?)));

        self.install(Some(transport));

        let mut state = self.lock();

        state.pairing = Some(Pairing {
            origin: DEMO_ORIGIN.to_owned(),
            token: None,
        });
        state.connection = ConnectionState::Connected;

        Ok(())
    }

    pub fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn install(&self, transport: Option<Arc<Transport>>) -> u64 {
        let mut state = self.lock();

        state.epoch += 1;
        state.transport = transport;
        state.invalidate_link();

        state.epoch
    }

    pub fn transport(&self) -> Result<Pinned, CoreError> {
        let state = self.lock();
        let transport = state.transport.clone().ok_or(CoreError::Unpaired)?;

        Ok(Pinned {
            transport,
            epoch: state.epoch,
        })
    }

    pub fn is_current(&self, pinned: &Pinned) -> bool {
        self.lock().epoch == pinned.epoch
    }

    pub fn set_connection(&self, connection: ConnectionState) {
        let changed = {
            let mut state = self.lock();
            let changed = state.connection != connection;

            if changed {
                state.connection = connection;
                state.revision += 1;
                state.invalidate_link();
            }

            changed
        };

        if changed {
            self.notifier.notify(ChangeScope::Connection);
            self.notifier.notify(ChangeScope::Inbox);
        }
    }

    pub fn touch(&self) {
        self.lock().revision += 1;
        self.notifier.notify(ChangeScope::Inbox);
    }

    pub fn scrubbed(&self, error: CoreError) -> CoreError {
        let token = self.lock().pairing.as_ref().and_then(|p| p.token.clone());

        scrub(error, &[token.as_deref().unwrap_or_default()])
    }

    pub fn guard<T>(
        self: &Arc<Self>,
        pinned: &Pinned,
        result: ApiResult<T>,
    ) -> Result<T, CoreError> {
        if !self.is_current(pinned) {
            return Err(stale());
        }

        match result {
            Ok(value) => Ok(value),
            Err(failure) if failure.is_unauthorized() => {
                self.unpaired();

                Err(CoreError::Unpaired)
            }
            Err(failure) => Err(self.scrubbed(into_core(failure))),
        }
    }
}
