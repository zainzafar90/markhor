use markhor_contract::background_task::{
    BackgroundTasksReply, BackgroundTasksUpdate, ShowBackgroundTasks,
};
use markhor_contract::block::ConversationList;

use super::{FixtureCheck, assert_round_trip};

pub const BACKGROUND_TYPED: &[FixtureCheck] = &[
    (
        "conversation-list-background",
        assert_round_trip::<ConversationList>,
    ),
    (
        "background-tasks-update",
        assert_round_trip::<BackgroundTasksUpdate>,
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
