use std::time::Duration;

use markhor_contract::agent_input_select::SelectOrder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub init: Duration,
    pub silence: Duration,
    pub interrupt_grace: Duration,
    pub kill_grace: Duration,
    pub select: SelectOrder,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            /* slow MCP servers take 30s each */
            init: Duration::from_secs(120),
            silence: Duration::from_secs(600),
            interrupt_grace: Duration::from_secs(5),
            kill_grace: Duration::from_secs(2),
            select: SelectOrder::Fair,
        }
    }
}
