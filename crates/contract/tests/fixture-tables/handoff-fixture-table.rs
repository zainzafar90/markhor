use markhor_contract::block::Block;
use markhor_contract::handoff::{HandoffPreview, SwitchAgentReply, SwitchAgentRequest};
use markhor_contract::rewind::Rewound;

use super::{FixtureCheck, assert_round_trip};

pub const HANDOFF_TYPED: &[FixtureCheck] = &[
    ("rewound-with-agent", assert_round_trip::<Rewound>),
    ("block-agent-switch", assert_round_trip::<Block>),
    ("block-agent-switch-no-brief", assert_round_trip::<Block>),
    ("block-agent-switch-mode-note", assert_round_trip::<Block>),
    (
        "switch-agent-request",
        assert_round_trip::<SwitchAgentRequest>,
    ),
    (
        "switch-agent-request-fresh",
        assert_round_trip::<SwitchAgentRequest>,
    ),
    (
        "switch-agent-request-expected",
        assert_round_trip::<SwitchAgentRequest>,
    ),
    ("reply-switch-agent", assert_round_trip::<SwitchAgentReply>),
    ("reply-handoff-preview", assert_round_trip::<HandoffPreview>),
    (
        "reply-handoff-preview-refused",
        assert_round_trip::<HandoffPreview>,
    ),
];
