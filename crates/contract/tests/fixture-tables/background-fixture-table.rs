use markhor_contract::background_task::{
    BackgroundTasksReply, BackgroundTasksUpdate, ShowBackgroundTasks,
};
use markhor_contract::block::ConversationList;
use markhor_contract::conversation_marks::{MarkChange, MarksReply};
use markhor_contract::idle_compaction::{IdleCompactionReply, IdleCompactionSetting};
use markhor_contract::shelf_setting::{ShelfReply, ShelfSetting};

use super::{FixtureCheck, assert_round_trip};

pub const BACKGROUND_TYPED: &[FixtureCheck] = &[
    ("settings-shelf", assert_round_trip::<ShelfSetting>),
    ("reply-shelf", assert_round_trip::<ShelfReply>),
    ("reply-shelf-unset", assert_round_trip::<ShelfReply>),
    (
        "conversation-mark-keep-on-deck",
        assert_round_trip::<MarkChange>,
    ),
    ("reply-marks-keep-on-deck", assert_round_trip::<MarksReply>),
    (
        "conversation-list-keep-on-deck",
        assert_round_trip::<ConversationList>,
    ),
    (
        "settings-idle-compaction",
        assert_round_trip::<IdleCompactionSetting>,
    ),
    (
        "reply-idle-compaction",
        assert_round_trip::<IdleCompactionReply>,
    ),
    (
        "conversation-list-background",
        assert_round_trip::<ConversationList>,
    ),
    (
        "background-tasks-update",
        assert_round_trip::<BackgroundTasksUpdate>,
    ),
    (
        "background-tasks-update-wakeup",
        assert_round_trip::<BackgroundTasksUpdate>,
    ),
    (
        "conversation-list-wakeup",
        assert_round_trip::<ConversationList>,
    ),
    (
        "conversation-list-cache",
        assert_round_trip::<ConversationList>,
    ),
    (
        "conversation-list-open-pr",
        assert_round_trip::<ConversationList>,
    ),
    (
        "settings-background-tasks",
        assert_round_trip::<ShowBackgroundTasks>,
    ),
    (
        "reply-background-tasks",
        assert_round_trip::<BackgroundTasksReply>,
    ),
];
