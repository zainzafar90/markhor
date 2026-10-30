use markhor_contract::agent_mcp::{ProjectAgentTools, ProjectAgentToolsReply};

use super::{FixtureCheck, assert_round_trip};

pub const AGENT_MCP_TYPED: &[FixtureCheck] = &[
    (
        "project-agent-tools",
        assert_round_trip::<ProjectAgentTools>,
    ),
    (
        "reply-project-agent-tools",
        assert_round_trip::<ProjectAgentToolsReply>,
    ),
];
