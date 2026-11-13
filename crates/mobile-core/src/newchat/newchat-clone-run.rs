use std::sync::{Arc, PoisonError};

use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::ids::ProjectId;

use crate::ffi::ffi_records::ChangeScope;
use crate::session::session_core::Session;

const MAX_PHASE_CHARS: usize = 40;

/* the one clone this phone is waiting on */
#[derive(Default)]
pub struct CloneRun {
    active: Option<ProjectId>,
    progress: Option<CloneProgress>,
}

impl CloneRun {
    pub fn begin(&mut self, id: ProjectId) {
        self.active = Some(id);
        self.progress = None;
    }

    pub fn end(&mut self) {
        self.active = None;
        self.progress = None;
    }

    /* frames for other projects are dropped */
    pub fn accept(&mut self, frame: CloneProgress) -> bool {
        if self.active != Some(frame.project_id) {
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
    pub(crate) fn begin_clone(&self, id: ProjectId) {
        self.clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .begin(id);
    }

    pub(crate) fn end_clone(&self) {
        self.clone_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .end();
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
