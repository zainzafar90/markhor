use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use markhor_contract::ids::TransferId;

use crate::sync::poison_lock::lock;
use crate::transfer::source_windows::Windows;

/* one driver per transfer: resends never double-run */
#[derive(Default, Clone)]
pub struct Running {
    ids: Arc<Mutex<HashSet<TransferId>>>,
    pub windows: Windows,
}

pub struct RunGuard {
    ids: Arc<Mutex<HashSet<TransferId>>>,
    id: TransferId,
}

impl Running {
    pub fn claim(&self, id: TransferId) -> Option<RunGuard> {
        let mut ids = lock(&self.ids);

        ids.insert(id).then(|| RunGuard {
            ids: self.ids.clone(),
            id,
        })
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        lock(&self.ids).remove(&self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transfer_runs_once_at_a_time_and_again_after_it_ends() {
        let running = Running::default();
        let id = TransferId::new_v7();
        let first = running.claim(id);

        assert!(first.is_some());
        assert!(running.claim(id).is_none());
        assert!(running.claim(TransferId::new_v7()).is_some());

        drop(first);

        assert!(running.claim(id).is_some());
    }
}
