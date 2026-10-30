use markhor_contract::share::{ShareExport, ShareRequest};

use super::{FixtureCheck, assert_round_trip};

pub const SHARE_TYPED: &[FixtureCheck] = &[
    ("share-request", assert_round_trip::<ShareRequest>),
    ("share-request-range", assert_round_trip::<ShareRequest>),
    ("reply-share-markdown", assert_round_trip::<ShareExport>),
    ("reply-share-items", assert_round_trip::<ShareExport>),
];
