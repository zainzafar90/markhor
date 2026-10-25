use zenro_contract::checkpoint::{
    RestoreDone, RestorePreview, RestorePreviewRequest, RestoreRequest,
};

use super::{FixtureCheck, assert_round_trip};

/* checkpoints: the dry run, the restore and its reply */
pub const CHECKPOINT_TYPED: &[FixtureCheck] = &[
    (
        "checkpoint-restore-preview-request",
        assert_round_trip::<RestorePreviewRequest>,
    ),
    (
        "reply-checkpoint-restore-preview",
        assert_round_trip::<RestorePreview>,
    ),
    (
        "checkpoint-restore-request",
        assert_round_trip::<RestoreRequest>,
    ),
    (
        "reply-checkpoint-restore-done",
        assert_round_trip::<RestoreDone>,
    ),
];
