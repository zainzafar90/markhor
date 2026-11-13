use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::runtime::Handle;

use crate::cache::cache_chats::ChatCache;
use crate::cache::cache_drafts::DraftStore;
use crate::cache::cache_outbox::OutboxStore;
use crate::cache::cache_store::CacheStore;
use crate::demo::demo_server::DemoServer;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_traits::CredentialVault;
use crate::pair::pair_record::Pairing;
use crate::session::session_deliveries::Deliveries;
use crate::session::session_gate::settle_loop;
pub use crate::session::session_pinned::{Cursor, Pinned};
use crate::session::session_shared_lock::shared_lock;
use crate::session::session_state::State;
use crate::wire::wire_http::build_client;
use crate::wire::wire_transport::Transport;

pub const DEMO_ORIGIN: &str = "https://demo.markhor.test";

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
    /* a second server's unsent data outlives corruption */
    pub(crate) keeps_unreadable: AtomicBool,
    pub(crate) vault_gate: Arc<Mutex<()>>,
    pub(crate) cache: Arc<CacheStore>,
    pub(crate) drafts: DraftStore,
    pub(crate) outbox: OutboxStore,
    pub(crate) retried: crate::cache::cache_retried::RetriedStore,
    pub(crate) deliveries: Mutex<Deliveries>,
    pub(crate) new_chat: Mutex<crate::newchat::newchat_memo::Memo>,
    pub(crate) clone_run: Mutex<crate::newchat::newchat_clone_run::CloneRun>,
    pub(crate) chat_cache: ChatCache,
    pub(crate) sinks: Mutex<Vec<std::sync::Weak<crate::chat::chat_ctx::ChatCtx>>>,
    pub(crate) options: Options,
    pub(crate) refresh_armed: AtomicBool,
    pub(crate) pairing_lock: Arc<Mutex<()>>,
    /* wipe owed but marker unwritable */
    pub(crate) owed_in_memory: AtomicBool,
    pub(crate) demo: bool,
    pub(crate) client: Option<reqwest::Client>,
    pub(crate) claiming: tokio::sync::Mutex<()>,
    pub(crate) gate: Arc<tokio::sync::RwLock<()>>,
    #[cfg(test)]
    pub(crate) hold_after_gate: Mutex<Option<Arc<crate::session::session_hook::Hold>>>,
}

pub fn stale_pairing() -> CoreError {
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
        let (bump_tx, bumps) = tokio::sync::mpsc::unbounded_channel();
        let mut initial = State::new(ConnectionState::Connecting);

        initial.bump_tx = Some(bump_tx);

        let session = Arc::new(Self {
            state: Mutex::new(initial),
            notifier,
            handle,
            vault,
            keeps_unreadable: AtomicBool::new(false),
            vault_gate: shared_lock(&options.cache_dir, "vault"),
            cache: Arc::new(CacheStore::new(options.cache_dir.clone())),
            drafts: DraftStore::new(options.cache_dir.clone()),
            outbox: OutboxStore::new(options.cache_dir.clone()),
            retried: crate::cache::cache_retried::RetriedStore::new(options.cache_dir.clone()),
            deliveries: Mutex::default(),
            new_chat: Mutex::default(),
            clone_run: Mutex::default(),
            chat_cache: ChatCache::new(options.cache_dir.clone()),
            sinks: Mutex::default(),
            pairing_lock: shared_lock(&options.cache_dir, "pairing"),
            options,
            refresh_armed: AtomicBool::new(false),
            owed_in_memory: AtomicBool::new(false),
            demo: client.is_none(),
            client,
            claiming: tokio::sync::Mutex::new(()),
            gate: Arc::default(),
            #[cfg(test)]
            hold_after_gate: Mutex::new(None),
        });

        session
            .handle
            .spawn(settle_loop(Arc::downgrade(&session), bumps));

        session.watch_drafts();

        session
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
            user_agent: "Markhor demo".to_owned(),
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

        state.pairing = Some(Pairing::new(DEMO_ORIGIN.to_owned(), None));
        state.connection = ConnectionState::Connected;

        state.steer = vec![
            markhor_contract::harness::Harness::Claude,
            markhor_contract::harness::Harness::Codex,
        ];

        state.harnesses = vec![
            markhor_contract::harness::Harness::Claude,
            markhor_contract::harness::Harness::Codex,
            markhor_contract::harness::Harness::Opencode,
        ];

        Ok(())
    }

    #[cfg(test)]
    pub async fn settle_now(&self) {
        let _write = self.gate.write().await;

        self.lock().apply_bump();
    }

    pub fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn install(&self, transport: Option<Arc<Transport>>) -> u64 {
        self.lock().begin_generation(transport)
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
}
