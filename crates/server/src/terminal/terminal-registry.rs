use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::{DEFAULT_IDLE_HOURS, EndReason, TerminalInfo};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::sync::poison_lock::lock;
use crate::terminal::config::TerminalConfig;
use crate::terminal::pty::Launch;
use crate::terminal::registry_rules::{Started, check_caps, known_terminal};
use crate::terminal::session::{Session, StartArgs};

pub(super) const CLOSE_WAIT: Duration = Duration::from_secs(15);

pub struct OpenSpec {
    pub id: TerminalId,
    pub conversation: ConversationId,
    pub owner: String,
    pub started_at: String,
    pub launch: Launch,
}

pub struct Opened {
    pub info: TerminalInfo,
    pub replayed: bool,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) live: HashMap<TerminalId, Arc<Session>>,
    /* ended shells stay listed, contentless, until closed */
    pub(super) ended: HashMap<TerminalId, TerminalInfo>,
}

pub(super) struct Inner {
    pub(super) store: Store,
    pub(super) shutdown: watch::Receiver<bool>,
    pub(super) state: Mutex<State>,
    pub(super) tasks: Mutex<Vec<JoinHandle<()>>>,
    config: TerminalConfig,
    idle_secs: AtomicU64,
}

/* in memory only */
#[derive(Clone)]
pub struct Terminals {
    pub(super) inner: Arc<Inner>,
}

impl Terminals {
    pub fn new(store: Store, shutdown: watch::Receiver<bool>, config: TerminalConfig) -> Self {
        Self {
            inner: Arc::new(Inner {
                store,
                shutdown,
                state: Mutex::default(),
                tasks: Mutex::default(),
                config,
                idle_secs: AtomicU64::new(u64::from(DEFAULT_IDLE_HOURS) * 3600),
            }),
        }
    }

    pub fn config(&self) -> &TerminalConfig {
        &self.inner.config
    }

    pub fn idle_limit(&self) -> Duration {
        Duration::from_secs(self.inner.idle_secs.load(Ordering::Relaxed))
    }

    /* running shells keep the limit they started with */
    pub fn set_idle_limit(&self, limit: Duration) {
        self.inner
            .idle_secs
            .store(limit.as_secs(), Ordering::Relaxed);
    }

    /* report shell only after group recorded for sweep */
    pub async fn open(&self, spec: OpenSpec) -> Result<Opened, OpError> {
        let id = spec.id;
        let running = match self.start_shell(spec)? {
            Started::Known(opened) => return Ok(opened),
            Started::New(running) => running,
        };
        let session = running.session.clone();
        let Some(recorded) = self.remember_group(&session).await else {
            lock(&self.inner.state).live.remove(&id);

            /* dropping last handles ends the shell and jobs */
            return Err(OpError::Persistence(
                "the terminal could not be recorded for cleanup".to_owned(),
            ));
        };
        let info = session.info();

        self.launch_supervisor(session, running, recorded);

        Ok(Opened {
            info,
            replayed: false,
        })
    }

    fn start_shell(&self, spec: OpenSpec) -> Result<Started, OpError> {
        let mut state = lock(&self.inner.state);

        if let Some(known) = known_terminal(&state, &spec)? {
            return Ok(Started::Known(Opened {
                info: known,
                replayed: true,
            }));
        }

        check_caps(&state, spec.conversation)?;

        if *self.inner.shutdown.borrow() {
            return Err(OpError::rejected(
                ErrorCode::Unsupported,
                "the server is stopping",
            ));
        }

        let running = Session::start(StartArgs {
            id: spec.id,
            conversation: spec.conversation,
            owner: spec.owner,
            started_at: spec.started_at,
            launch: spec.launch,
            idle_limit: self.idle_limit(),
        })
        .map_err(OpError::Persistence)?;

        state.live.insert(spec.id, running.session.clone());

        Ok(Started::New(running))
    }

    pub fn get(&self, id: TerminalId) -> Option<Arc<Session>> {
        lock(&self.inner.state).live.get(&id).cloned()
    }

    /* ended shell answers with its end, no content */
    pub fn ended(&self, id: TerminalId) -> Option<TerminalInfo> {
        lock(&self.inner.state).ended.get(&id).cloned()
    }

    pub async fn list(&self, conversation: ConversationId) -> Vec<TerminalInfo> {
        let (live, ended): (Vec<_>, Vec<_>) = {
            let state = lock(&self.inner.state);

            (
                state
                    .live
                    .values()
                    .filter(|session| session.conversation == conversation)
                    .cloned()
                    .collect(),
                state
                    .ended
                    .values()
                    .filter(|info| info.conversation_id == conversation)
                    .cloned()
                    .collect(),
            )
        };
        let mut found =
            futures::future::join_all(live.iter().map(|session| session.info_now())).await;

        found.extend(ended);
        found.sort_by(|a, b| a.started_at.cmp(&b.started_at));

        found
    }

    /* closed tab is gone; ended one is dismissed */
    pub async fn close(&self, id: TerminalId) -> Result<TerminalInfo, OpError> {
        let Some(session) = self.get(id) else {
            return lock(&self.inner.state)
                .ended
                .remove(&id)
                .ok_or_else(|| OpError::not_found("terminal not found"));
        };
        let mut ended = session.shared.ended.subscribe();

        session.request_end(EndReason::Closed);

        let waited = tokio::time::timeout(CLOSE_WAIT, ended.wait_for(|end| end.is_some())).await;

        if !matches!(waited, Ok(Ok(_))) {
            return Err(OpError::Persistence(
                "the terminal did not end in time".to_owned(),
            ));
        }

        let info = session.info();

        lock(&self.inner.state).ended.remove(&id);

        Ok(info)
    }
}
