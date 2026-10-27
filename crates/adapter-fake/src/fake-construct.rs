use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::fake_adapter::FakeAdapter;
use crate::fake_barriers::Barriers;
use crate::fake_cuts::FakeCuts;
use crate::fake_notes::FakeNotes;
use crate::fake_probe::FakeProbes;
use crate::fake_reconcile::{ReconcilePlan, env_plan};
use crate::fake_sessions::FakeSessions;
use crate::fake_steer::FakeSteers;

impl FakeAdapter {
    pub fn new(barriers: Arc<Barriers>) -> Arc<Self> {
        Arc::new(Self::with_override(barriers, None))
    }

    /* the env answer beats each prompt's directive */
    pub fn from_env(barriers: Arc<Barriers>) -> Result<Arc<Self>, String> {
        Ok(Arc::new(Self::with_override(barriers, env_plan()?)))
    }

    pub(crate) fn with_override(
        barriers: Arc<Barriers>,
        reconcile_override: Option<ReconcilePlan>,
    ) -> Self {
        Self {
            plans: Mutex::new(VecDeque::new()),
            starts: Mutex::new(Vec::new()),
            warm_starts: Mutex::new(Vec::new()),
            parking: Arc::default(),
            release_hangs: AtomicBool::new(false),
            decisions: Arc::new(Mutex::new(Vec::new())),
            answers: Arc::new(Mutex::new(Vec::new())),
            reconciles: Mutex::new(Vec::new()),
            hanging: Mutex::new(Vec::new()),
            reconcile_override,
            barriers,
            probes: FakeProbes::default(),
            steering: FakeSteers::default(),
            sessions: FakeSessions::default(),
            notes: FakeNotes::default(),
            cuts: FakeCuts::default(),
        }
    }
}
