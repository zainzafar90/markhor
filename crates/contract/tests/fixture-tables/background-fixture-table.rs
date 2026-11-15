use markhor_contract::background_task::{
    BackgroundTasksReply, BackgroundTasksUpdate, ShowBackgroundTasks,
};
use markhor_contract::block::ConversationList;
use markhor_contract::idle_compaction::{IdleCompactionReply, IdleCompactionSetting};

use super::{FixtureCheck, assert_round_trip};

pub const BACKGROUND_TYPED: &[FixtureCheck] = &[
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
