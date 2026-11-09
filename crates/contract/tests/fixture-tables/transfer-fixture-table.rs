use markhor_contract::block::Block;
use markhor_contract::transfer::{PreviewTransfer, StartTransfer, TransferPreview, TransferView};
use markhor_contract::transfer_inbox::{
    BeginInbox, CommitInbox, FinishMove, InboxStatus, StageBlocks,
};
use markhor_contract::transfer_link::ChatMove;
use markhor_contract::transfer_manifest::{BlocksPage, LockRequest, Locked};
use markhor_contract::transfer_steps::{SourceFacts, TargetFacts, TargetQuery};

use super::{FixtureCheck, assert_round_trip};

pub const TRANSFER_TYPED: &[FixtureCheck] = &[
    ("block-agent-switch-moved", assert_round_trip::<Block>),
    (
        "transfer-preview-request",
        assert_round_trip::<PreviewTransfer>,
    ),
    ("transfer-start-request", assert_round_trip::<StartTransfer>),
    (
        "transfer-preview-request-account",
        assert_round_trip::<PreviewTransfer>,
    ),
    (
        "transfer-start-request-account",
        assert_round_trip::<StartTransfer>,
    ),
    (
        "reply-transfer-preview-accounts",
        assert_round_trip::<TransferPreview>,
    ),
    (
        "reply-transfer-view-account",
        assert_round_trip::<TransferView>,
    ),
    (
        "transfer-target-query-account",
        assert_round_trip::<TargetQuery>,
    ),
    (
        "transfer-target-facts-accounts",
        assert_round_trip::<TargetFacts>,
    ),
    (
        "transfer-begin-inbox-account",
        assert_round_trip::<BeginInbox>,
    ),
    (
        "reply-transfer-preview",
        assert_round_trip::<TransferPreview>,
    ),
    (
        "reply-transfer-preview-refused",
        assert_round_trip::<TransferPreview>,
    ),
    (
        "reply-transfer-preview-too-long",
        assert_round_trip::<TransferPreview>,
    ),
    ("reply-transfer-view", assert_round_trip::<TransferView>),
    ("transfer-source-facts", assert_round_trip::<SourceFacts>),
    ("transfer-target-query", assert_round_trip::<TargetQuery>),
    ("transfer-target-facts", assert_round_trip::<TargetFacts>),
    ("transfer-lock-request", assert_round_trip::<LockRequest>),
    ("transfer-locked", assert_round_trip::<Locked>),
    ("transfer-locked-sealed", assert_round_trip::<Locked>),
    ("transfer-blocks-page", assert_round_trip::<BlocksPage>),
    ("transfer-begin-inbox", assert_round_trip::<BeginInbox>),
    ("transfer-stage-blocks", assert_round_trip::<StageBlocks>),
    ("transfer-commit-inbox", assert_round_trip::<CommitInbox>),
    ("transfer-finish-move", assert_round_trip::<FinishMove>),
    ("reply-transfer-inbox", assert_round_trip::<InboxStatus>),
    (
        "reply-transfer-inbox-files",
        assert_round_trip::<InboxStatus>,
    ),
    ("transfer-chat-move", assert_round_trip::<ChatMove>),
    ("transfer-chat-move-noted", assert_round_trip::<ChatMove>),
];
