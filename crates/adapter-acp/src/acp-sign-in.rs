use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use tokio::sync::watch;

use crate::acp_call::{CallError, await_response};
use crate::acp_init::{AgentCaps, AuthMethod, initialize_params, parse_init};
use crate::acp_io::Conn;
use crate::acp_launch::spawn_agent_with;
use crate::acp_process::ProcessGroup;
use crate::acp_session::describe;
use crate::acp_sign_in_link::{BROWSER_HELPER, SignInLink};
use crate::acp_sign_in_stderr::read_links;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

/* the agent's own Google account method */
pub const GOOGLE_METHOD: &str = "oauth-personal";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthState {
    SignedIn,
    SignedOut,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SignInError {
    #[error("the agent does not offer Google sign-in")]
    NoGoogleMethod,
    #[error("sign-in was cancelled")]
    Cancelled,
    #[error("sign-in did not finish in time")]
    TimedOut,
    #[error("{0}")]
    Failed(String),
}

/* terminal methods excluded; they need a person */
pub fn google_method(methods: &[AuthMethod]) -> Option<&AuthMethod> {
    methods
        .iter()
        .find(|method| method.id == GOOGLE_METHOD && method.terminal_args.is_none())
}

fn report<F: FnMut(SignInLink)>(shared: &Mutex<F>, link: SignInLink) {
    let mut on_link = shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    on_link(link);
}

pub(crate) struct Session {
    pub(crate) conn: Conn,
    group: ProcessGroup,
    drain: tokio::task::JoinHandle<()>,
}

impl Session {
    pub(crate) fn open(
        spec: &AcpAgentSpec,
        cwd: &Path,
        browser: Option<&str>,
        on_link: impl FnMut(SignInLink) + Send + 'static,
    ) -> Result<Self, String> {
        let shared = Arc::new(Mutex::new(on_link));
        let from_stdout = shared.clone();
        let env: Vec<(&str, &str)> = browser
            .map(|helper| ("BROWSER", helper))
            .into_iter()
            .collect();
        let (group, pipes) = spawn_agent_with(spec, &cwd.to_string_lossy(), None, &env)
            .map_err(|error| error.to_string())?;
        let stderr = pipes.stderr;
        let drain = tokio::spawn(read_links(stderr, move |link| report(&shared, link)));

        Ok(Self {
            conn: Conn::attach_with_links(
                pipes.stdin,
                pipes.stdout,
                Some(Box::new(move |link| report(&from_stdout, link))),
            ),
            group,
            drain,
        })
    }

    pub(crate) async fn close(mut self, kill_grace: Duration) {
        self.drain.abort();
        drop(self.conn);
        self.group.stop(Duration::ZERO, kill_grace).await;
    }
}

pub(crate) async fn handshake(
    conn: &mut Conn,
    timeouts: Timeouts,
) -> Result<Option<AgentCaps>, String> {
    let id = conn.request("initialize", &initialize_params());

    match await_response(conn, id, timeouts.initialize, |_, _| {}).await {
        Ok(result) => parse_init(&result).map(Some),
        Err(error) if error.is_auth_required() => Ok(None),
        Err(error) => Err(describe("initialize", &error)),
    }
}

async fn probe(conn: &mut Conn, cwd: &Path, timeouts: Timeouts) -> Result<AuthState, String> {
    if handshake(conn, timeouts).await?.is_none() {
        return Ok(AuthState::SignedOut);
    }

    let params = json!({ "cwd": cwd.to_string_lossy(), "mcpServers": [] });
    let id = conn.request("session/new", &params);

    match await_response(conn, id, timeouts.session_new, |_, _| {}).await {
        Ok(_) => Ok(AuthState::SignedIn),
        Err(error) if error.is_auth_required() => Ok(AuthState::SignedOut),
        Err(error) => Err(describe("session/new", &error)),
    }
}

/* empty folder; never reads its credentials */
pub async fn check_auth(
    spec: &AcpAgentSpec,
    cwd: &Path,
    timeouts: Timeouts,
) -> Result<AuthState, String> {
    let mut session = Session::open(spec, cwd, None, |_| {})?;
    let state = probe(&mut session.conn, cwd, timeouts).await;

    session.close(timeouts.kill_grace).await;

    state
}

async fn authenticate(conn: &mut Conn, method: &str, wait: Duration) -> Result<(), SignInError> {
    let id = conn.request("authenticate", &json!({ "methodId": method }));

    match await_response(conn, id, wait, |_, _| {}).await {
        Ok(_) => Ok(()),
        Err(CallError::TimedOut) => Err(SignInError::TimedOut),
        Err(error) => Err(SignInError::Failed(describe("authenticate", &error))),
    }
}

async fn run_sign_in(
    conn: &mut Conn,
    timeouts: Timeouts,
    wait: Duration,
) -> Result<(), SignInError> {
    let caps = handshake(conn, timeouts)
        .await
        .map_err(SignInError::Failed)?
        .ok_or_else(|| SignInError::Failed("the agent asked to sign in first".to_owned()))?;
    let method = google_method(&caps.auth_methods).ok_or(SignInError::NoGoogleMethod)?;

    authenticate(conn, &method.id.clone(), wait).await
}

/* the agent keeps the token; we only wait */
pub async fn sign_in(
    spec: &AcpAgentSpec,
    cwd: &Path,
    timeouts: Timeouts,
    wait: Duration,
    mut cancel: watch::Receiver<bool>,
    on_link: impl FnMut(SignInLink) + Send + 'static,
) -> Result<(), SignInError> {
    /* helper prints the link; no browser */
    let mut session =
        Session::open(spec, cwd, Some(BROWSER_HELPER), on_link).map_err(SignInError::Failed)?;
    let outcome = tokio::select! {
        done = run_sign_in(&mut session.conn, timeouts, wait) => done,
        _ = cancel.wait_for(|stop| *stop) => Err(SignInError::Cancelled),
    };

    session.close(timeouts.kill_grace).await;

    outcome
}

#[cfg(test)]
#[path = "acp-sign-in-tests.rs"]
mod tests;
