use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub initialize: Duration,
    pub session_new: Duration,
    /* a load replays the whole history */
    pub session_load: Duration,
    pub set_model: Duration,
    /* no update this long: tell the person, never kill */
    pub silence: Duration,
    /* after session/cancel, before the agent is killed */
    pub cancel_grace: Duration,
    pub kill_grace: Duration,
    /* a command probe waits this long for the command list */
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
            kill_grace: Duration::from_secs(2),
            probe_settle: Duration::from_secs(3),
        }
    }
}
