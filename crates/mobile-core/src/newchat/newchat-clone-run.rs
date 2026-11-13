use std::future::Future;
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::{CloneProject, ProjectReply};
use tokio::sync::Notify;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ChangeScope;
use crate::session::session_core::Session;
use crate::session::session_pinned::Pinned;
use crate::wire::wire_api_projects as api;
use crate::wire::wire_result::{ApiResult, Failure};
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

const MAX_PHASE_CHARS: usize = 40;

/* the one clone this phone is waiting on */
#[derive(Default)]
pub struct CloneRun {
    active: Option<(ProjectId, Arc<Notify>)>,
    progress: Option<CloneProgress>,
}

impl CloneRun {
    pub fn begin(&mut self, id: ProjectId) -> Arc<Notify> {
        let stop = Arc::new(Notify::new());

        self.active = Some((id, Arc::clone(&stop)));
        self.progress = None;

        stop
    }

    pub fn stopper(&self) -> Option<(ProjectId, Arc<Notify>)> {
        self.active.clone()
    }

    /* a newer clone keeps its state */
    pub fn end(&mut self, id: ProjectId) {
        if self.active.as_ref().map(|(active, _)| *active) != Some(id) {
            return;
        }

        self.active = None;
        self.progress = None;
    }

    /* frames for other projects are dropped */
    pub fn accept(&mut self, frame: CloneProgress) -> bool {
        if self.active.as_ref().map(|(id, _)| *id) != Some(frame.project_id) {
            return false;
        }

        self.progress = Some(frame);

        true
    }

    pub fn label(&self) -> String {
        self.progress.as_ref().map(label_of).unwrap_or_default()
    }
}

pub fn label_of(frame: &CloneProgress) -> String {
    let phase: String = frame
        .phase
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_PHASE_CHARS)
        .collect();

    match frame.percent {
        Some(percent) => format!("{phase} {}%", percent.min(100)),
        None => phase,
    }
}

impl Session {
    fn begin_clone(&self, id: ProjectId) -> Arc<Notify> {
        self.clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .begin(id)
    }

    fn end_clone(&self, id: ProjectId) {
        self.clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .end(id);
    }

    /* local stop and server cancel end silently */
    pub(crate) async fn run_clone(
        self: &Arc<Self>,
        transport: &Pinned,
        body: &CloneProject,
    ) -> Result<ProjectReply, CoreError> {
        let stop = self.begin_clone(body.project_id);
        let retrying = retry_idempotent(
            || api::clone_project(transport, body),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        );
        let sent = until_stopped(&stop, retrying).await;

        self.end_clone(body.project_id);

        let Some(sent) = sent else {
            return Err(CoreError::Cancelled);
        };

        self.guard(transport, retried(sent)).map_err(silence_cancel)
    }

    /* stops the waiting here, then the clone there */
    pub async fn cancel_clone(self: &Arc<Self>) -> Result<(), CoreError> {
        let running = self
            .clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .stopper();
        let Some((id, stop)) = running else {
            return Ok(());
        };

        stop.notify_one();

        let transport = self.transport()?;
        let result = api::cancel_clone(&transport, id).await;

        self.guard(&transport, result)
    }

    pub(crate) fn apply_clone_progress(self: &Arc<Self>, frame: CloneProgress) {
        let kept = self
            .clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .accept(frame);

        if kept {
            self.notifier.notify(ChangeScope::Clone);
        }
    }

    /* empty when no frame has arrived */
    pub fn clone_progress(&self) -> String {
        self.clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .label()
    }
}

/* same project id joins the running clone */
fn retried<T>(outcome: RetryOutcome<T>) -> ApiResult<T> {
    match outcome {
        RetryOutcome::Ok(value) => Ok(value),
        RetryOutcome::Unauthorized => Err(Failure::Unauthorized),
        RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => Err(failure),
    }
}

/* None when stopped first */
pub(crate) async fn until_stopped<T>(stop: &Notify, work: impl Future<Output = T>) -> Option<T> {
    tokio::select! {
        done = work => Some(done),
        () = stop.notified() => None,
    }
}

fn silence_cancel(error: CoreError) -> CoreError {
    match error {
        CoreError::Rejected { ref code, .. } if code == "clone_cancelled" => CoreError::Cancelled,
        other => other,
    }
}
