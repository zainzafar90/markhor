/* at most one worker per pairing generation */
#[derive(Default)]
pub struct Deliveries {
    worker: Option<u64>,
    rewake: bool,
}

impl Deliveries {
    /* true: the caller starts the worker */
    pub fn claim(&mut self, pairing_gen: u64) -> bool {
        if self.worker == Some(pairing_gen) {
            return false;
        }

        self.worker = Some(pairing_gen);

        true
    }

    /* idle check shares claim's lock; no wake missed */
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

    pub fn remember_wake(&mut self) {
        self.rewake = true;
    }

    /* true once per remembered wake */
    pub fn take_rewake(&mut self) -> bool {
        std::mem::take(&mut self.rewake)
    }

    pub fn clear(&mut self) {
        self.worker = None;
        self.rewake = false;
    }
}
