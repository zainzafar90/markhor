use std::collections::HashMap;

/* one live delivery loop per command id; a newer one replaces it */
#[derive(Default)]
pub struct Deliveries {
    next: u64,
    active: HashMap<String, u64>,
}

impl Deliveries {
    pub fn begin(&mut self, command: &str) -> u64 {
        self.next += 1;
        self.active.insert(command.to_owned(), self.next);

        self.next
    }

    pub fn holds(&self, command: &str, serial: u64) -> bool {
        self.active.get(command) == Some(&serial)
    }

    pub fn running(&self, command: &str) -> bool {
        self.active.contains_key(command)
    }

    pub fn end(&mut self, command: &str, serial: u64) {
        if self.holds(command, serial) {
            self.active.remove(command);
        }
    }

    pub fn cancel(&mut self, command: &str) {
        self.active.remove(command);
    }

    pub fn clear(&mut self) {
        self.active.clear();
    }
}
