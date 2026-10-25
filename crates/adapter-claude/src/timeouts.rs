use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub init: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    pub kill_grace: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            init: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            kill_grace: Duration::from_secs(2),
        }
    }
}
