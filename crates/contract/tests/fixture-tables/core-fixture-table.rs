use markhor_contract::block::{Block, BlockPage, ConversationList};
use markhor_contract::command::SubmitCommand;
use markhor_contract::event::EventEnvelope;
use markhor_contract::question::{QuestionAnswerBody, QuestionReply};
use markhor_contract::reply::{AcceptedReply, EnvironmentInfo};
use markhor_contract::write::{
    AbandonReply, ApprovalDecisionBody, ApprovalReply, ConversationCreatedReply,
    ConversationRenamedReply, CreateConversation, OkReply, RenameConversation, ResolveCommand,
    SendAgainReply,
};

use super::{FixtureCheck, assert_round_trip};

pub const CORE_TYPED: &[FixtureCheck] = &[
    (
        "command-submit-queue-next",
        assert_round_trip::<SubmitCommand>,
    ),
    (
        "command-submit-interrupt",
        assert_round_trip::<SubmitCommand>,
    ),
    (
        "conversation-create",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-create-with-harness",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-created-reply",
        assert_round_trip::<ConversationCreatedReply>,
    ),
    (
        "conversation-rename",
        assert_round_trip::<RenameConversation>,
    ),
    (
        "conversation-renamed-reply",
        assert_round_trip::<ConversationRenamedReply>,
    ),
    ("command-resolve", assert_round_trip::<ResolveCommand>),
    ("reply-ok", assert_round_trip::<OkReply>),
    ("reply-abandon-abandoned", assert_round_trip::<AbandonReply>),
    ("reply-abandon-exists", assert_round_trip::<AbandonReply>),
    ("reply-send-again", assert_round_trip::<SendAgainReply>),
    ("reply-accepted", assert_round_trip::<AcceptedReply>),
    ("reply-replayed", assert_round_trip::<AcceptedReply>),
    ("environment", assert_round_trip::<EnvironmentInfo>),
    ("environment-acp", assert_round_trip::<EnvironmentInfo>),
    (
        "conversation-create-acp",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-created-reply-acp",
        assert_round_trip::<ConversationCreatedReply>,
    ),
    ("conversation-list", assert_round_trip::<ConversationList>),
    (
        "conversation-list-outcome",
        assert_round_trip::<ConversationList>,
    ),
    ("block-page", assert_round_trip::<BlockPage>),
    ("block-approval", assert_round_trip::<Block>),
    ("block-tool-exit", assert_round_trip::<Block>),
    ("block-tool-background", assert_round_trip::<Block>),
    ("block-tool-images", assert_round_trip::<Block>),
    ("block-tool-burst", assert_round_trip::<Block>),
    (
        "burst-tool-call-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "tool-result-images-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "tool-result-exit-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    ("run-notice-envelope", assert_round_trip::<EventEnvelope>),
    (
        "run-todos-explained-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "run-notice-compaction-failed-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "run-notice-approval-refused-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "run-notice-auto-resume-stopped-envelope",
        assert_round_trip::<EventEnvelope>,
    ),
    ("block-question", assert_round_trip::<Block>),
    ("block-compaction", assert_round_trip::<Block>),
    ("question-answer", assert_round_trip::<QuestionAnswerBody>),
    ("reply-question", assert_round_trip::<QuestionReply>),
    ("block-user-recovered", assert_round_trip::<Block>),
    ("block-run-status-account", assert_round_trip::<Block>),
    (
        "approval-decision",
        assert_round_trip::<ApprovalDecisionBody>,
    ),
    ("reply-approval", assert_round_trip::<ApprovalReply>),
];
