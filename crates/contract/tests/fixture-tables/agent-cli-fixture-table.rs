use markhor_contract::agent_cli::{AgentCliList, AgentUpdateReply};

use super::{FixtureCheck, assert_round_trip};

pub const AGENT_CLI_TYPED: &[FixtureCheck] = &[
    ("reply-agent-cli-list", assert_round_trip::<AgentCliList>),
    ("reply-agent-update", assert_round_trip::<AgentUpdateReply>),
];
