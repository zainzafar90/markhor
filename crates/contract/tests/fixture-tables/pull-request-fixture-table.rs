use markhor_contract::event::EventEnvelope;
use markhor_contract::pull_request_chat::OpenPrChat;
use markhor_contract::pull_request_detail::{PrDetail, PrPatchReply};
use markhor_contract::pull_request_draft::PrDraftList;
use markhor_contract::pull_request_list::PrList;
use markhor_contract::pull_request_write::{PrWriteReply, PrWriteRequest};

use super::{FixtureCheck, assert_round_trip};

pub const PULL_REQUEST_TYPED: &[FixtureCheck] = &[
    ("reply-pr-list", assert_round_trip::<PrList>),
    ("reply-pr-detail", assert_round_trip::<PrDetail>),
    ("reply-pr-detail-degraded", assert_round_trip::<PrDetail>),
    ("reply-pr-patch", assert_round_trip::<PrPatchReply>),
    (
        "reply-pr-patch-too-large",
        assert_round_trip::<PrPatchReply>,
    ),
    ("pr-write-comment", assert_round_trip::<PrWriteRequest>),
    ("pr-write-reply", assert_round_trip::<PrWriteRequest>),
    ("pr-write-resolve", assert_round_trip::<PrWriteRequest>),
    ("pr-write-review", assert_round_trip::<PrWriteRequest>),
    ("pr-write-ready", assert_round_trip::<PrWriteRequest>),
    ("pr-write-edit", assert_round_trip::<PrWriteRequest>),
    ("pr-write-rerun", assert_round_trip::<PrWriteRequest>),
    (
        "pr-write-update-branch",
        assert_round_trip::<PrWriteRequest>,
    ),
    (
        "pr-write-delete-branch",
        assert_round_trip::<PrWriteRequest>,
    ),
    ("pr-write-revert", assert_round_trip::<PrWriteRequest>),
    (
        "pr-write-approve-workflows",
        assert_round_trip::<PrWriteRequest>,
    ),
    ("pr-write-open", assert_round_trip::<PrWriteRequest>),
    ("pr-write-react", assert_round_trip::<PrWriteRequest>),
    ("pr-write-reaction", assert_round_trip::<PrWriteRequest>),
    ("pr-write-edit-comment", assert_round_trip::<PrWriteRequest>),
    ("pr-write-auto-merge", assert_round_trip::<PrWriteRequest>),
    ("pr-write-labels", assert_round_trip::<PrWriteRequest>),
    ("pr-write-reviewers", assert_round_trip::<PrWriteRequest>),
    ("pr-chat-open", assert_round_trip::<OpenPrChat>),
    ("reply-pr-write", assert_round_trip::<PrWriteReply>),
    ("reply-pr-drafts", assert_round_trip::<PrDraftList>),
    ("event-pr-updated", assert_round_trip::<EventEnvelope>),
];
