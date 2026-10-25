use zenro_contract::model_list::ModelsReply;
use zenro_contract::usage_limits::LimitsReply;
use zenro_contract::usage_summary::{ChatUsageReply, UsageSummaryReply};

use super::{FixtureCheck, assert_round_trip};

pub const USAGE_TYPED: &[FixtureCheck] = &[
    ("reply-chat-usage", assert_round_trip::<ChatUsageReply>),
    ("reply-models", assert_round_trip::<ModelsReply>),
    ("reply-usage-limits", assert_round_trip::<LimitsReply>),
    (
        "reply-usage-summary",
        assert_round_trip::<UsageSummaryReply>,
    ),
];
