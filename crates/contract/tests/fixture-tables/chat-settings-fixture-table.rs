use zenro_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use zenro_contract::conversation_marks::{MarkChange, MarksReply};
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
    ("conversation-mark-seen", assert_round_trip::<MarkChange>),
    ("conversation-mark-snooze", assert_round_trip::<MarkChange>),
    ("reply-marks", assert_round_trip::<MarksReply>),
];
