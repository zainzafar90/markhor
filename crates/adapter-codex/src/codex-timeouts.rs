use std::time::Duration;

use markhor_contract::agent_input_select::SelectOrder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub handshake: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    pub kill_grace: Duration,
    pub reconcile: Duration,
    pub select: SelectOrder,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            handshake: Duration::from_secs(30),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            kill_grace: Duration::from_secs(2),
            reconcile: Duration::from_secs(30),
            select: SelectOrder::Fair,
        }
    }
}
