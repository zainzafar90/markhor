use std::collections::{HashMap, HashSet};

/* one live delivery loop per command id; a newer one replaces it */
#[derive(Default)]
pub struct Deliveries {
    next: u64,
    active: HashMap<String, u64>,
    /* a reconnect arrived while this loop was still running */
    rearm: HashSet<String>,
}

impl Deliveries {
    pub fn begin(&mut self, command: &str) -> u64 {
        self.next += 1;
        self.active.insert(command.to_owned(), self.next);
        self.rearm.remove(command);

        self.next
    }

    pub fn holds(&self, command: &str, serial: u64) -> bool {
        self.active.get(command) == Some(&serial)
    }

    pub fn running(&self, command: &str) -> bool {
        self.active.contains_key(command)
    }

    /* true: a loop is running and will start again when it ends */
    pub fn reconnect(&mut self, command: &str) -> bool {
        let running = self.running(command);

        if running {
            self.rearm.insert(command.to_owned());
        }

        running
    }

    /* true: a reconnect was waiting on this loop */
    pub fn end(&mut self, command: &str, serial: u64) -> bool {
        if !self.holds(command, serial) {
            return false;
        }

        self.active.remove(command);

        self.rearm.remove(command)
    }

    pub fn cancel(&mut self, command: &str) {
        self.active.remove(command);
        self.rearm.remove(command);
    }

    pub fn clear(&mut self) {
        self.active.clear();
        self.rearm.clear();
    }
}
