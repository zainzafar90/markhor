use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use markhor_contract::adapter::{
    AdapterEvent, CutError, CutPoint, CutQuery, TailQuery, TurnEndStatus,
};

use crate::fake_lock::lock;
use crate::fake_turn::Turn;

/* cut questions asked, a scripted refusal, turn-id reports */
#[derive(Default)]
pub struct FakeCuts {
    queries: Mutex<Vec<CutQuery>>,
    tails: Mutex<Vec<TailQuery>>,
    refusal: Mutex<Option<CutError>>,
    native_turns: AtomicBool,
    no_boundary: AtomicBool,
}

impl FakeCuts {
    pub fn refuse(&self, refusal: Option<CutError>) {
        *lock(&self.refusal) = refusal;
    }

    pub fn track_native_turns(&self) {
        self.native_turns.store(true, Ordering::SeqCst);
    }

    pub fn leave_boundary_open(&self) {
        self.no_boundary.store(true, Ordering::SeqCst);
    }

    pub fn tracking(&self) -> bool {
        self.native_turns.load(Ordering::SeqCst)
    }

    pub fn queries(&self) -> Vec<CutQuery> {
        lock(&self.queries).clone()
    }

    pub fn tails(&self) -> Vec<TailQuery> {
        lock(&self.tails).clone()
    }

    pub fn tail(&self, query: TailQuery) -> Result<String, CutError> {
        if let Some(refusal) = lock(&self.refusal).clone() {
            return Err(refusal);
        }

        let point = format!("fake-tail:{}", query.run_id);

        lock(&self.tails).push(query);

        Ok(point)
    }

    pub fn answer(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        if let Some(refusal) = lock(&self.refusal).clone() {
            return Err(refusal);
        }

        let point = format!("fake-cut:{}", query.drops_run);

        lock(&self.queries).push(query);

        if self.no_boundary.load(Ordering::SeqCst) {
            return Ok(None);
        }

        Ok(Some(point))
    }
}

impl Turn {
    /* completed end follows turn id; false: nobody listens */
    pub(crate) async fn report_native_turn(&self, event: &AdapterEvent) -> bool {
        let completed = matches!(
            event,
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }
        );

        if !self.native_turns || !completed {
            return true;
        }

        let turn_ref = format!("fake-turn:{}", self.request.run_id);

        self.events
            .send(AdapterEvent::NativeTurn { turn_ref })
            .await
            .is_ok()
    }
}
