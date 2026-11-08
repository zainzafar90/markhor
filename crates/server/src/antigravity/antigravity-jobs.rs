use std::path::PathBuf;
use std::sync::Arc;

use markhor_adapter_acp::{AcpAgentSpec, SignInError, sign_in};
use markhor_contract::antigravity::AntigravityProblem;
use tokio::sync::watch;

use crate::acp::config::add_agent;
use crate::antigravity::install::install;
use crate::antigravity::layout::empty_folder;
use crate::antigravity::pin::Pin;
use crate::antigravity::service::Antigravity;
use crate::antigravity::spec::managed_spec;

pub fn spawn_install(service: Arc<Antigravity>, pin: Pin, cancel: watch::Receiver<bool>) {
    tokio::spawn(async move {
        let problem = run_install(&service, &pin, cancel).await;

        service.state().end(problem);
    });
}

/* saved entry goes live through the watcher */
async fn run_install(
    service: &Antigravity,
    pin: &Pin,
    cancel: watch::Receiver<bool>,
) -> Option<AntigravityProblem> {
    let config = &service.config;
    let entry = match install(&service.root(), pin, &config.limits, cancel).await {
        Ok(entry) => entry,
        Err(error) => {
            tracing::warn!(class = error.class(), "Antigravity install ended");

            return error.problem();
        }
    };

    match save_agent(service, entry) {
        Ok(()) => None,
        Err(()) => Some(AntigravityProblem::DiskFailed),
    }
}

fn save_agent(service: &Antigravity, entry: PathBuf) -> Result<(), ()> {
    let config = &service.config;
    let spec = managed_spec(entry, config.args.clone()).map_err(|_| {
        tracing::warn!(class = "spec-invalid", "Antigravity launch line is invalid");
    })?;

    add_agent(&config.data_dir, spec).map_err(|_| {
        tracing::warn!(
            class = "config-write",
            "Antigravity could not be saved as an agent"
        );
    })?;

    (config.on_saved)();

    Ok(())
}

pub fn spawn_sign_in(service: Arc<Antigravity>, spec: AcpAgentSpec, cancel: watch::Receiver<bool>) {
    tokio::spawn(async move {
        let problem = run_sign_in(&service, &spec, cancel).await;

        service.state().end(problem);
    });
}

async fn run_sign_in(
    service: &Arc<Antigravity>,
    spec: &AcpAgentSpec,
    cancel: watch::Receiver<bool>,
) -> Option<AntigravityProblem> {
    let config = &service.config;
    let folder = empty_folder(&service.root());

    if tokio::fs::create_dir_all(&folder).await.is_err() {
        return Some(AntigravityProblem::DiskFailed);
    }

    let owner = service.clone();
    let outcome = sign_in(
        spec,
        &folder,
        config.timeouts,
        config.sign_in_wait,
        cancel,
        move |link| owner.state().set_link(link),
    )
    .await;

    match outcome {
        Ok(()) => None,
        Err(SignInError::Cancelled) => None,
        Err(SignInError::TimedOut) => Some(AntigravityProblem::SignInTimedOut),
        Err(error) => {
            tracing::warn!(class = sign_in_class(&error), "Antigravity sign-in ended");

            Some(AntigravityProblem::SignInFailed)
        }
    }
}

fn sign_in_class(error: &SignInError) -> &'static str {
    match error {
        SignInError::NoGoogleMethod => "no-google-method",
        SignInError::Cancelled => "cancelled",
        SignInError::TimedOut => "timed-out",
        SignInError::Failed(_) => "failed",
    }
}
