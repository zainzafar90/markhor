use markhor_contract::adapter::CutError;

use crate::fake_adapter::FakeAdapter;
use crate::fake_lock::lock;
use crate::fake_script::Script;

pub(crate) enum Plan {
    Run(Script),
    FailStart(String),
    Refuse(String),
}

impl FakeAdapter {
    pub fn push_script(&self, script: Script) {
        lock(&self.plans).push_back(Plan::Run(script));
    }

    pub fn fail_next_start(&self, message: &str) {
        lock(&self.plans).push_back(Plan::FailStart(message.to_owned()));
    }

    /* refused before any parked agent is taken */
    pub fn refuse_next_turn(&self, message: &str) {
        lock(&self.plans).push_back(Plan::Refuse(message.to_owned()));
    }

    /* every cut check fails with this until cleared */
    pub fn refuse_cuts(&self, refusal: Option<CutError>) {
        self.cuts.refuse(refusal);
    }

    /* cut checks find no message after the kept turn */
    pub fn leave_boundary_open(&self) {
        self.cuts.leave_boundary_open();
    }

    /* completed turns report their own turn id */
    pub fn track_native_turns(&self) {
        self.cuts.track_native_turns();
    }
}
