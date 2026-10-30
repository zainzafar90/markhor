use markhor_contract::model_favourites::{ModelFavourites, SetModelFavourite};
use markhor_contract::model_list::ModelsReply;
use markhor_contract::usage_limits::LimitsReply;
use markhor_contract::usage_summary::{ChatUsageReply, UsageSummaryReply};

use super::{FixtureCheck, assert_round_trip};

pub const USAGE_TYPED: &[FixtureCheck] = &[
    ("reply-chat-usage", assert_round_trip::<ChatUsageReply>),
    ("reply-models", assert_round_trip::<ModelsReply>),
    (
        "model-favourite-set",
        assert_round_trip::<SetModelFavourite>,
    ),
    (
        "reply-model-favourites",
        assert_round_trip::<ModelFavourites>,
    ),
    ("reply-usage-limits", assert_round_trip::<LimitsReply>),
    (
        "reply-usage-summary",
        assert_round_trip::<UsageSummaryReply>,
    ),
];
