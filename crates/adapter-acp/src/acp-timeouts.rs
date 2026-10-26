use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub initialize: Duration,
    pub session_new: Duration,
    pub session_load: Duration,
    pub set_model: Duration,
    /* no update this long: notify, never kill */
    pub silence: Duration,
    pub cancel_grace: Duration,
    /* a finished agent gets this long to exit alone */
    pub exit_grace: Duration,
    pub kill_grace: Duration,
    pub probe_settle: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            initialize: Duration::from_secs(30),
            session_new: Duration::from_secs(60),
            session_load: Duration::from_secs(120),
            set_model: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            cancel_grace: Duration::from_secs(10),
            exit_grace: Duration::from_secs(1),
            kill_grace: Duration::from_secs(2),
            probe_settle: Duration::from_secs(3),
        }
    }
}
