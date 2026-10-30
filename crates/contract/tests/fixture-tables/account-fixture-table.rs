use markhor_contract::account::{
    AccountList, AccountReply, AddAccountRequest, RemovedAccount, RenameAccountRequest,
};
use markhor_contract::block::{Block, ConversationList};
use markhor_contract::event::EventEnvelope;
use markhor_contract::handoff::{SwitchAgentReply, SwitchAgentRequest};
use markhor_contract::usage_limits::LimitsReply;

use super::{FixtureCheck, assert_round_trip};

pub const ACCOUNT_TYPED: &[FixtureCheck] = &[
    (
        "account-event-usage-limits-observed",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "account-event-conversation-created",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "account-event-conversation-agent-switched",
        assert_round_trip::<EventEnvelope>,
    ),
    (
        "conversation-list-account",
        assert_round_trip::<ConversationList>,
    ),
    ("reply-account-list", assert_round_trip::<AccountList>),
    (
        "account-add-request",
        assert_round_trip::<AddAccountRequest>,
    ),
    (
        "account-add-request-folder",
        assert_round_trip::<AddAccountRequest>,
    ),
    (
        "account-rename-request",
        assert_round_trip::<RenameAccountRequest>,
    ),
    ("reply-account", assert_round_trip::<AccountReply>),
    ("reply-account-removed", assert_round_trip::<RemovedAccount>),
    (
        "switch-agent-request-account",
        assert_round_trip::<SwitchAgentRequest>,
    ),
    (
        "reply-switch-agent-account",
        assert_round_trip::<SwitchAgentReply>,
    ),
    ("block-agent-switch-account", assert_round_trip::<Block>),
    (
        "reply-usage-limits-accounts",
        assert_round_trip::<LimitsReply>,
    ),
];
