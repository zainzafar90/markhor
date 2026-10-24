use zenro_contract::chat_settings::{ChatSettings, ChatSettingsReply};

use super::{FixtureCheck, assert_round_trip};

pub const CHAT_SETTINGS_TYPED: &[FixtureCheck] = &[
    ("chat-settings", assert_round_trip::<ChatSettings>),
    (
        "reply-chat-settings",
        assert_round_trip::<ChatSettingsReply>,
    ),
];
