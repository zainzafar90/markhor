use zenro_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use zenro_contract::reply::ErrorReply;

use super::{FixtureCheck, assert_round_trip};

pub const CHAT_SETTINGS_TYPED: &[FixtureCheck] = &[
    ("chat-settings", assert_round_trip::<ChatSettings>),
    (
        "reply-chat-settings",
        assert_round_trip::<ChatSettingsReply>,
    ),
    (
        "reply-error-settings-conflict",
        assert_round_trip::<ErrorReply>,
    ),
];
