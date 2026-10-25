use zenro_contract::agent_commands::AgentCommandsReply;
use zenro_contract::draft_stash::{SaveStash, StashList, StashSaved, StashTaken};

use super::{FixtureCheck, assert_round_trip};

pub const COMPOSER_TYPED: &[FixtureCheck] = &[
    ("stash-save", assert_round_trip::<SaveStash>),
    ("reply-stash-list", assert_round_trip::<StashList>),
    ("reply-stash-saved", assert_round_trip::<StashSaved>),
    ("reply-stash-taken", assert_round_trip::<StashTaken>),
    (
        "reply-agent-commands",
        assert_round_trip::<AgentCommandsReply>,
    ),
];
