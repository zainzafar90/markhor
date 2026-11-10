use markhor_contract::schedule_run::{ScheduleRunList, ScheduleRunReply};
use markhor_contract::schedule_task::{
    CreateScheduleTask, ResumeAtReset, ResumeOfferReply, ScheduleTaskList, ScheduleTaskReply,
    SetScheduleEnabled, UpdateScheduleTask,
};

use super::{FixtureCheck, assert_round_trip};

pub const SCHEDULE_TYPED: &[FixtureCheck] = &[
    (
        "schedule-task-create",
        assert_round_trip::<CreateScheduleTask>,
    ),
    (
        "schedule-task-create-acp",
        assert_round_trip::<CreateScheduleTask>,
    ),
    (
        "schedule-task-create-once",
        assert_round_trip::<CreateScheduleTask>,
    ),
    (
        "schedule-task-update",
        assert_round_trip::<UpdateScheduleTask>,
    ),
    (
        "schedule-task-enabled",
        assert_round_trip::<SetScheduleEnabled>,
    ),
    (
        "schedule-resume-request",
        assert_round_trip::<ResumeAtReset>,
    ),
    (
        "reply-schedule-resume-offer",
        assert_round_trip::<ResumeOfferReply>,
    ),
    (
        "reply-schedule-resume-offer-armed",
        assert_round_trip::<ResumeOfferReply>,
    ),
    ("reply-schedule-run", assert_round_trip::<ScheduleRunReply>),
    ("reply-schedule-runs", assert_round_trip::<ScheduleRunList>),
    (
        "reply-schedule-task",
        assert_round_trip::<ScheduleTaskReply>,
    ),
    (
        "reply-schedule-tasks",
        assert_round_trip::<ScheduleTaskList>,
    ),
];
