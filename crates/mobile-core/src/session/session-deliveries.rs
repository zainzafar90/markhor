/* at most one delivery worker runs, for one pairing generation */
#[derive(Default)]
pub struct Deliveries {
    worker: Option<u64>,
}

impl Deliveries {
    /* true: the caller starts a worker for this generation */
    pub fn claim(&mut self, pairing_gen: u64) -> bool {
        if self.worker == Some(pairing_gen) {
            return false;
        }

        self.worker = Some(pairing_gen);

        true
    }

    /* true: the worker ends. The idle check shares the lock with claim, so no wake is missed. */
    pub fn release_if(&mut self, pairing_gen: u64, idle: impl FnOnce() -> bool) -> bool {
        if self.worker != Some(pairing_gen) {
            return true;
        }

        let done = idle();

        if done {
            self.worker = None;
        }

        done
    }

    pub fn clear(&mut self) {
        self.worker = None;
    }
}
