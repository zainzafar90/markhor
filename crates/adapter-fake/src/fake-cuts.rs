use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use zenro_contract::adapter::{CutError, CutPoint, CutQuery};

use crate::fake_lock::lock;

/* cut questions asked, a scripted refusal, turn-id reports */
#[derive(Default)]
pub struct FakeCuts {
    queries: Mutex<Vec<CutQuery>>,
    refusal: Mutex<Option<CutError>>,
    native_turns: AtomicBool,
}

impl FakeCuts {
    pub fn refuse(&self, refusal: Option<CutError>) {
        *lock(&self.refusal) = refusal;
    }

    pub fn track_native_turns(&self) {
        self.native_turns.store(true, Ordering::SeqCst);
    }

    pub fn tracking(&self) -> bool {
        self.native_turns.load(Ordering::SeqCst)
    }

    pub fn queries(&self) -> Vec<CutQuery> {
        lock(&self.queries).clone()
    }

    pub fn answer(&self, query: CutQuery) -> Result<CutPoint, CutError> {
        if let Some(refusal) = lock(&self.refusal).clone() {
            return Err(refusal);
        }

        let point = format!("fake-cut:{}", query.drops_run);

        lock(&self.queries).push(query);

        Ok(Some(point))
    }
}
