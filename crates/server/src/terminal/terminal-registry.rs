use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use zenro_contract::ids::{ConversationId, TerminalId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::terminal::{EndReason, TerminalInfo};

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::sync::poison_lock::lock;
use crate::terminal::config::TerminalConfig;
use crate::terminal::pty::Launch;
use crate::terminal::registry_rules::{check_caps, known_terminal};
use crate::terminal::session::{Session, StartArgs};

const CLOSE_WAIT: Duration = Duration::from_secs(15);
/* a viewer with nobody on it for this long is ended */
pub const IDLE_LIMIT: Duration = Duration::from_secs(12 * 60 * 60);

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
    /* ended shells stay listed, with no content, until closed */
    pub(super) ended: HashMap<TerminalId, TerminalInfo>,
}

pub(super) struct Inner {
    pub(super) store: Store,
    pub(super) shutdown: watch::Receiver<bool>,
    pub(super) state: Mutex<State>,
    pub(super) tasks: Mutex<Vec<JoinHandle<()>>>,
    config: TerminalConfig,
}

/* every live terminal of this server, in memory only */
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
            }),
        }
    }

    pub fn config(&self) -> &TerminalConfig {
        &self.inner.config
    }

    pub fn open(&self, spec: OpenSpec) -> Result<Opened, OpError> {
        let mut state = lock(&self.inner.state);

        if let Some(known) = known_terminal(&state, &spec)? {
            return Ok(Opened {
                info: known,
                replayed: true,
            });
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
            idle_limit: IDLE_LIMIT,
        })
        .map_err(OpError::Persistence)?;
        let session = running.session.clone();
        let info = session.info();

        state.live.insert(spec.id, session.clone());
        drop(state);
        self.launch_supervisor(session, running);

        Ok(Opened {
            info,
            replayed: false,
        })
    }

    pub fn get(&self, id: TerminalId) -> Option<Arc<Session>> {
        lock(&self.inner.state).live.get(&id).cloned()
    }

    /* an ended shell answers with its end and no content */
    pub fn ended(&self, id: TerminalId) -> Option<TerminalInfo> {
        lock(&self.inner.state).ended.get(&id).cloned()
    }

    pub fn list(&self, conversation: ConversationId) -> Vec<TerminalInfo> {
        let state = lock(&self.inner.state);
        let mut found: Vec<TerminalInfo> = state
            .live
            .values()
            .filter(|session| session.conversation == conversation)
            .map(|session| session.info())
            .chain(
                state
                    .ended
                    .values()
                    .filter(|info| info.conversation_id == conversation)
                    .cloned(),
            )
            .collect();

        found.sort_by(|a, b| a.started_at.cmp(&b.started_at));

        found
    }

    /* a closed tab is gone; an ended one is only dismissed */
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
