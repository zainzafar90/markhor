use zenro_contract::agent_commands::AgentCommandsReply;
use zenro_contract::attachment::{AttachmentStatus, NewAttachment};
use zenro_contract::block::Block;
use zenro_contract::command::SubmitCommand;
use zenro_contract::draft_stash::{SaveStash, StashList, StashSaved, StashTaken};
use zenro_contract::event::EventEnvelope;
use zenro_contract::queue_edit::SteerQueued;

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
    ("command-submit-steer", assert_round_trip::<SubmitCommand>),
    ("command-steer-queued", assert_round_trip::<SteerQueued>),
    (
        "command-submit-attachments",
        assert_round_trip::<SubmitCommand>,
    ),
    ("attachment-create", assert_round_trip::<NewAttachment>),
    (
        "reply-attachment-status",
        assert_round_trip::<AttachmentStatus>,
    ),
    ("block-user-attachments", assert_round_trip::<Block>),
    ("block-user-steering", assert_round_trip::<Block>),
    (
        "attachment-event-accepted",
        assert_round_trip::<EventEnvelope>,
    ),
    /* checked by fixture_rules */
    ("fingerprint-vector-attachments", |_| {}),
];
