use std::sync::Arc;
use std::sync::atomic::Ordering;

use markhor_contract::adapter::{ApprovalDecision, QuestionAnswer, TurnRequest};
use markhor_contract::ids::ConversationId;
use markhor_contract::reconcile::ReconcileRequest;

use crate::fake_adapter::FakeAdapter;
use crate::fake_barriers::Barriers;
use crate::fake_lock::lock;
use crate::fake_warm::mark_busy;

impl FakeAdapter {
    pub fn barriers(&self) -> Arc<Barriers> {
        self.barriers.clone()
    }

    pub fn starts(&self) -> Vec<TurnRequest> {
        lock(&self.starts).clone()
    }

    pub fn warm_starts(&self) -> Vec<bool> {
        lock(&self.warm_starts).clone()
    }

    /* stands in for parked background work */
    pub fn mark_warm_busy(&self, conversation_id: ConversationId, busy: bool) {
        mark_busy(&self.parking, conversation_id, busy);
    }

    /* every later release never settles */
    pub fn hang_releases(&self) {
        self.release_hangs.store(true, Ordering::SeqCst);
    }

    pub fn decisions(&self) -> Vec<ApprovalDecision> {
        lock(&self.decisions).clone()
    }

    pub fn answers(&self) -> Vec<QuestionAnswer> {
        lock(&self.answers).clone()
    }

    pub fn reconciles(&self) -> Vec<ReconcileRequest> {
        lock(&self.reconciles).clone()
    }
}
