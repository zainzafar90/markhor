use markhor_contract::block::{Block, BlockPage};
use markhor_contract::bookmark::{BookmarkChange, BookmarkList, BookmarkReply};
use markhor_contract::chat_find::ChatFindResults;
use markhor_contract::event::ResyncRequired;
use markhor_contract::rewind::{
    ForkReply, ForkRequest, RewindPreview, RewindPreviewRequest, RewindReply, RewindRequest,
    RewindStateReply, RewindUndone, UndoRewindRequest,
};
use markhor_contract::search::SearchResults;
use markhor_contract::timeline::{TimelineTurns, TurnPreview};

use super::{FixtureCheck, assert_round_trip};

pub const FIND_TYPED: &[FixtureCheck] = &[
    ("block-page-active-run", assert_round_trip::<BlockPage>),
    ("block-page-queue-skip", assert_round_trip::<BlockPage>),
    ("block-page-chat-open", assert_round_trip::<BlockPage>),
    ("search-results", assert_round_trip::<SearchResults>),
    ("chat-find-results", assert_round_trip::<ChatFindResults>),
    ("timeline-turns", assert_round_trip::<TimelineTurns>),
    ("turn-preview", assert_round_trip::<TurnPreview>),
    ("bookmark-change", assert_round_trip::<BookmarkChange>),
    ("bookmark-reply", assert_round_trip::<BookmarkReply>),
    ("bookmark-list", assert_round_trip::<BookmarkList>),
    ("block-user-bookmarked", assert_round_trip::<Block>),
    (
        "rewind-preview-request",
        assert_round_trip::<RewindPreviewRequest>,
    ),
    ("reply-rewind-preview", assert_round_trip::<RewindPreview>),
    (
        "reply-rewind-preview-reasons",
        assert_round_trip::<RewindPreview>,
    ),
    (
        "reply-rewind-preview-unavailable",
        assert_round_trip::<RewindPreview>,
    ),
    (
        "reply-rewind-preview-not-applicable",
        assert_round_trip::<RewindPreview>,
    ),
    ("rewind-request", assert_round_trip::<RewindRequest>),
    (
        "rewind-request-chat-only",
        assert_round_trip::<RewindRequest>,
    ),
    ("reply-rewind", assert_round_trip::<RewindReply>),
    ("reply-rewind-state", assert_round_trip::<RewindStateReply>),
    (
        "reply-rewind-state-none",
        assert_round_trip::<RewindStateReply>,
    ),
    (
        "rewind-undo-request",
        assert_round_trip::<UndoRewindRequest>,
    ),
    ("reply-rewind-undone", assert_round_trip::<RewindUndone>),
    ("fork-request", assert_round_trip::<ForkRequest>),
    ("reply-fork", assert_round_trip::<ForkReply>),
    ("block-user-rewound", assert_round_trip::<Block>),
    ("block-fork-seam", assert_round_trip::<Block>),
    (
        "stream-resync-required",
        assert_round_trip::<ResyncRequired>,
    ),
];
