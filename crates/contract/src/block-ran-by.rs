use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::harness::Harness;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RanBy {
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
}
