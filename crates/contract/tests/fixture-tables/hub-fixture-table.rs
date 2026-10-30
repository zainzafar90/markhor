use markhor_contract::device::{PairClaim, PairedDevice};
use markhor_contract::peer::PeerList;

use super::{FixtureCheck, assert_round_trip};

pub const HUB_TYPED: &[FixtureCheck] = &[
    ("peer-list", assert_round_trip::<PeerList>),
    ("pair-claim", assert_round_trip::<PairClaim>),
    ("reply-paired-device", assert_round_trip::<PairedDevice>),
];
