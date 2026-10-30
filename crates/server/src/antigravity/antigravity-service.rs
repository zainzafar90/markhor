use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use markhor_adapter_acp::{AcpAgentSpec, AuthState, Timeouts, check_auth};
use markhor_contract::antigravity::{AntigravityStatus, AntigravityView};
use markhor_contract::reply::ErrorCode;
use tokio::time::timeout;

use crate::antigravity::error::Limits;
use crate::antigravity::jobs::{spawn_install, spawn_sign_in};
use crate::antigravity::layout::{agent_root, empty_folder, installed_entry, installed_version};
use crate::antigravity::pin::{Pin, Unsupported, launch_args};
use crate::antigravity::spec::{HOME_VAR, check_home, managed_spec};
use crate::antigravity::state::{Kind, State};
use crate::op_error::OpError;

/* a status read never waits longer than this on the agent */
const CHECK_WITHIN: Duration = Duration::from_secs(20);

pub struct Config {
    pub data_dir: PathBuf,
    pub pin: Result<Pin, Unsupported>,
    pub args: Vec<String>,
    pub limits: Limits,
    pub timeouts: Timeouts,
    /* how long sign-in waits for the person in the browser */
    pub sign_in_wait: Duration,
    pub home: Option<OsString>,
    pub is_loaded: Box<dyn Fn() -> bool + Send + Sync>,
}

impl Config {
    pub fn production(data_dir: PathBuf, is_loaded: Box<dyn Fn() -> bool + Send + Sync>) -> Self {
        Self {
            data_dir,
            pin: crate::antigravity::pin::current_pin(),
            args: launch_args(std::env::consts::OS),
            limits: Limits::default(),
            timeouts: Timeouts::default(),
            sign_in_wait: Duration::from_secs(330),
            home: std::env::var_os(HOME_VAR),
            is_loaded,
        }
    }
}

pub struct Antigravity {
    pub(super) config: Config,
    state: Mutex<State>,
}

impl Antigravity {
    pub fn new(config: Config) -> Arc<Self> {
        Arc::new(Self {
            config,
            state: Mutex::new(State::new()),
        })
    }

    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn root(&self) -> PathBuf {
        agent_root(&self.config.data_dir)
    }

    fn entry(&self) -> Option<PathBuf> {
        let pin = self.config.pin.as_ref().ok()?;

        installed_entry(&self.root(), &pin.entry)
    }

    pub(super) fn spec(&self) -> Result<AcpAgentSpec, OpError> {
        let entry = self
            .entry()
            .ok_or_else(|| OpError::invalid("Antigravity is not installed"))?;

        managed_spec(entry, self.config.args.clone()).map_err(OpError::invalid)
    }

    pub async fn view(&self) -> AntigravityView {
        let (running, problem) = {
            let state = self.state();

            (state.running(), state.problem)
        };
        let version = self
            .config
            .pin
            .as_ref()
            .ok()
            .and_then(|pin| installed_version(&self.root(), &pin.entry));
        let status = match (&self.config.pin, running, &version) {
            (Err(_), _, _) => AntigravityStatus::Unsupported,
            (_, Some(Kind::Install), _) => AntigravityStatus::Installing,
            (_, Some(Kind::SignIn), _) => AntigravityStatus::SigningIn,
            (_, None, None) => AntigravityStatus::NotInstalled,
            (_, None, Some(_)) => self.checked_status().await,
        };

        AntigravityView {
            status,
            version,
            loaded: (self.config.is_loaded)(),
            problem,
        }
    }

    async fn checked_status(&self) -> AntigravityStatus {
        let known = self.state().fresh_auth();
        let auth = match known {
            Some(auth) => Some(auth),
            None => self.ask_agent().await,
        };

        match auth {
            Some(AuthState::SignedIn) => AntigravityStatus::Ready,
            Some(AuthState::SignedOut) => AntigravityStatus::SignedOut,
            None => AntigravityStatus::Unknown,
        }
    }

    async fn ask_agent(&self) -> Option<AuthState> {
        let spec = self.spec().ok()?;
        let folder = empty_folder(&self.root());

        tokio::fs::create_dir_all(&folder).await.ok()?;

        let asked = check_auth(&spec, &folder, self.config.timeouts);
        let answer = match timeout(CHECK_WITHIN, asked).await {
            Ok(Ok(state)) => Some(state),
            Ok(Err(_)) | Err(_) => {
                tracing::warn!(class = "check-failed", "Antigravity sign-in check failed");

                None
            }
        };

        if let Some(state) = answer {
            self.state().remember(state);
        }

        answer
    }

    pub async fn install(self: &Arc<Self>) -> Result<AntigravityView, OpError> {
        let pin = self
            .config
            .pin
            .clone()
            .map_err(|error| OpError::rejected(ErrorCode::Unsupported, error.to_string()))?;
        let cancel = {
            let mut state = self.state();

            if state.running() == Some(Kind::Install) {
                None
            } else if state.running().is_some() {
                return Err(OpError::invalid("Finish sign-in first"));
            } else {
                Some(state.begin(Kind::Install))
            }
        };

        if let Some(cancel) = cancel {
            spawn_install(self.clone(), pin, cancel);
        }

        Ok(self.view().await)
    }

    pub async fn sign_in(self: &Arc<Self>) -> Result<AntigravityView, OpError> {
        check_home(self.config.home.clone()).map_err(OpError::invalid)?;

        let spec = self.spec()?;
        let cancel = {
            let mut state = self.state();

            match state.running() {
                Some(Kind::SignIn) => None,
                Some(Kind::Install) => return Err(OpError::invalid("Wait for the install")),
                None => Some(state.begin(Kind::SignIn)),
            }
        };

        if let Some(cancel) = cancel {
            spawn_sign_in(self.clone(), spec, cancel);
        }

        Ok(self.view().await)
    }

    pub async fn cancel(&self) -> AntigravityView {
        self.state().cancel();

        self.view().await
    }
}
