use markhor_contract::agent_cli::{AgentCliList, AgentUpdateReply};
use markhor_contract::antigravity::{AntigravityCallback, AntigravityView};

use super::{FixtureCheck, assert_round_trip};

pub const AGENT_CLI_TYPED: &[FixtureCheck] = &[
    ("reply-agent-cli-list", assert_round_trip::<AgentCliList>),
    ("reply-agent-update", assert_round_trip::<AgentUpdateReply>),
    ("reply-antigravity", assert_round_trip::<AntigravityView>),
    (
        "reply-antigravity-ready",
        assert_round_trip::<AntigravityView>,
    ),
    (
        "reply-antigravity-signing-in",
        assert_round_trip::<AntigravityView>,
    ),
    (
        "request-antigravity-callback",
        assert_round_trip::<AntigravityCallback>,
    ),
];
