use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub start: Duration,
    pub request: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    /* a completed end waits for sent steers */
    pub steer_hold: Duration,
    /* no event, not even a heartbeat */
    pub quiet: Duration,
    pub server_idle: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            start: Duration::from_secs(30),
            request: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            steer_hold: Duration::from_secs(30),
            quiet: Duration::from_secs(45),
            server_idle: Duration::from_secs(600),
        }
    }
}
