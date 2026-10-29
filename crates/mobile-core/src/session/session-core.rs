use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use tokio::runtime::Handle;

use crate::demo::demo_server::DemoServer;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::ffi::ffi_traits::CredentialVault;
use crate::pair::pair_record::Pairing;
use crate::session::session_state::State;
use crate::wire::wire_result::{ApiResult, into_core};
use crate::wire::wire_transport::Transport;

pub const DEMO_ORIGIN: &str = "https://demo.zenro.test";

pub struct Options {
    pub allow_loopback_http: bool,
}

pub struct Session {
    pub(crate) state: Mutex<State>,
    transport: RwLock<Option<Arc<Transport>>>,
    pub(crate) notifier: Notifier,
    pub(crate) handle: Handle,
    pub(crate) vault: Option<Arc<dyn CredentialVault>>,
    pub(crate) options: Options,
    pub(crate) refresh_armed: AtomicBool,
    pub(crate) demo: bool,
}

impl Session {
    fn build(
        handle: Handle,
        notifier: Notifier,
        vault: Option<Arc<dyn CredentialVault>>,
        options: Options,
        demo: bool,
    ) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State::new(ConnectionState::Connecting)),
            transport: RwLock::new(None),
            notifier,
            handle,
            vault,
            options,
            refresh_armed: AtomicBool::new(false),
            demo,
        })
    }

    pub fn new(
        handle: Handle,
        notifier: Notifier,
        vault: Arc<dyn CredentialVault>,
        options: Options,
    ) -> Arc<Self> {
        Self::build(handle, notifier, Some(vault), options, false)
    }

    /* a session that serves fixtures and never touches the network */
    pub fn demo(handle: Handle, notifier: Notifier) -> Result<Arc<Self>, CoreError> {
        let options = Options {
            allow_loopback_http: false,
        };
        let session = Self::build(handle, notifier, None, options, true);

        session.enter_demo()?;

        Ok(session)
    }

    /* a fresh demo world, as if just paired */
    pub fn enter_demo(&self) -> Result<(), CoreError> {
        self.set_transport(Some(Arc::new(Transport::Demo(DemoServer::new()?))));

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

    pub fn set_transport(&self, transport: Option<Arc<Transport>>) {
        *self
            .transport
            .write()
            .unwrap_or_else(PoisonError::into_inner) = transport;
    }

    pub fn transport(&self) -> Result<Arc<Transport>, CoreError> {
        let held = self
            .transport
            .read()
            .unwrap_or_else(PoisonError::into_inner);

        held.clone().ok_or(CoreError::Unpaired)
    }

    pub fn set_connection(&self, connection: ConnectionState) {
        let changed = {
            let mut state = self.lock();
            let changed = state.connection != connection;

            state.connection = connection;
            state.revision += u64::from(changed);
            changed
        };

        if changed {
            self.notifier.notify(ChangeScope::Connection);
            self.notifier.notify(ChangeScope::Inbox);
        }
    }

    /* the inbox view moved: new revision, one coalesced call */
    pub fn touch(&self) {
        self.lock().revision += 1;
        self.notifier.notify(ChangeScope::Inbox);
    }

    /* a 401 means the phone was unpaired: forget everything */
    pub fn guard<T>(&self, result: ApiResult<T>) -> Result<T, CoreError> {
        match result {
            Ok(value) => Ok(value),
            Err(failure) if failure.is_unauthorized() => {
                self.unpaired();

                Err(CoreError::Unpaired)
            }
            Err(failure) => Err(into_core(failure)),
        }
    }
}
