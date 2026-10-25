use zenro_contract::chat_find::ChatFindResults;
use zenro_contract::timeline::{TimelineTurns, TurnPreview};

use super::{FixtureCheck, assert_round_trip};

pub const FIND_TYPED: &[FixtureCheck] = &[
    ("chat-find-results", assert_round_trip::<ChatFindResults>),
    ("timeline-turns", assert_round_trip::<TimelineTurns>),
    ("turn-preview", assert_round_trip::<TurnPreview>),
];
