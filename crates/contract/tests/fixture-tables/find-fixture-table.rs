use zenro_contract::block::{Block, BlockPage};
use zenro_contract::bookmark::{BookmarkChange, BookmarkList, BookmarkReply};
use zenro_contract::chat_find::ChatFindResults;
use zenro_contract::event::ResyncRequired;
use zenro_contract::search::SearchResults;
use zenro_contract::timeline::{TimelineTurns, TurnPreview};

use super::{FixtureCheck, assert_round_trip};

/* search, find, timeline, stream and active-run page replies */
pub const FIND_TYPED: &[FixtureCheck] = &[
    ("block-page-active-run", assert_round_trip::<BlockPage>),
    ("search-results", assert_round_trip::<SearchResults>),
    ("chat-find-results", assert_round_trip::<ChatFindResults>),
    ("timeline-turns", assert_round_trip::<TimelineTurns>),
    ("turn-preview", assert_round_trip::<TurnPreview>),
    ("bookmark-change", assert_round_trip::<BookmarkChange>),
    ("bookmark-reply", assert_round_trip::<BookmarkReply>),
    ("bookmark-list", assert_round_trip::<BookmarkList>),
    ("block-user-bookmarked", assert_round_trip::<Block>),
    (
        "stream-resync-required",
        assert_round_trip::<ResyncRequired>,
    ),
];
