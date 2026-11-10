use markhor_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use markhor_contract::conversation_marks::{MarkChange, MarksReply};
use markhor_contract::queue_edit::{EditCommand, MoveCommand};
use markhor_contract::reply::ErrorReply;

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
    ("command-edit", assert_round_trip::<EditCommand>),
    ("command-move", assert_round_trip::<MoveCommand>),
    ("conversation-mark-seen", assert_round_trip::<MarkChange>),
    ("conversation-mark-snooze", assert_round_trip::<MarkChange>),
    ("reply-marks", assert_round_trip::<MarksReply>),
    (
        "conversation-mark-auto-resume",
        assert_round_trip::<MarkChange>,
    ),
    ("reply-marks-auto-resume", assert_round_trip::<MarksReply>),
];
