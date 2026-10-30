use jiff::Timestamp;
use markhor_contract::ids::{ConversationId, ScheduleTaskId};
use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::ScheduleCreator;

use super::*;
use crate::schedule::task_row::TaskRow;

fn at(text: &str) -> i64 {
    text.parse::<Timestamp>().unwrap().as_second()
}

fn task(schedule: Schedule, catch_up_minutes: u32) -> TaskRow {
    TaskRow {
        task_id: ScheduleTaskId::new_v7(),
        name: "check".to_owned(),
        prompt: "go".to_owned(),
        schedule,
        time_zone: "UTC".to_owned(),
        target: ScheduleTarget::Chat {
            conversation_id: ConversationId::new_v7(),
        },
        enabled: true,
        created_by: ScheduleCreator::Person,
        version: 1,
        anchor_at: at("2026-10-01T00:00:00Z"),
        next_due_at: None,
        paused_reason: None,
        catch_up_minutes,
        limit_guard_percent: 95,
        moved_on_seq: None,
        created_at: String::new(),
    }
}

fn morning() -> Schedule {
    Schedule::AtTime {
        time: "09:00".to_owned(),
        weekdays: Vec::new(),
    }
}

#[test]
fn an_at_time_task_forty_minutes_late_still_runs_inside_its_catch_up() {
    let plan = plan_fire(&task(morning(), 60), at("2026-10-26T09:40:00Z")).unwrap();

    assert_eq!(
        plan,
        Plan::Fire {
            due: at("2026-10-26T09:00:00Z"),
            next: Some(at("2026-10-27T09:00:00Z")),
        }
    );
}

#[test]
fn an_at_time_task_two_hours_late_is_missed_not_run() {
    let plan = plan_fire(&task(morning(), 60), at("2026-10-26T11:00:00Z")).unwrap();

    assert_eq!(
        plan,
        Plan::Miss {
            due: at("2026-10-26T09:00:00Z"),
            late_minutes: 120,
            next: Some(at("2026-10-27T09:00:00Z")),
        }
    );
}

#[test]
fn a_zero_catch_up_misses_any_late_run() {
    let plan = plan_fire(&task(morning(), 0), at("2026-10-26T09:00:01Z")).unwrap();

    assert!(matches!(plan, Plan::Miss { .. }));
}

#[test]
fn a_week_long_outage_leaves_one_miss_for_the_latest_due_time() {
    let plan = plan_fire(&task(morning(), 60), at("2026-11-02T12:00:00Z")).unwrap();

    assert_eq!(
        plan,
        Plan::Miss {
            due: at("2026-11-02T09:00:00Z"),
            late_minutes: 180,
            next: Some(at("2026-11-03T09:00:00Z")),
        }
    );
}

#[test]
fn an_every_task_hours_late_runs_once_and_lands_back_on_its_grid() {
    let mut every = task(Schedule::Every { minutes: 30 }, 60);

    every.anchor_at = at("2026-10-26T10:00:00Z");

    let plan = plan_fire(&every, at("2026-10-26T13:10:00Z")).unwrap();

    assert_eq!(
        plan,
        Plan::Fire {
            due: at("2026-10-26T13:00:00Z"),
            next: Some(at("2026-10-26T13:30:00Z")),
        }
    );
}

#[test]
fn a_once_task_has_no_next_run_after_it_fires() {
    let once = Schedule::Once {
        at: "2026-10-26T09:00".to_owned(),
    };
    let plan = plan_fire(&task(once, 60), at("2026-10-26T09:00:02Z")).unwrap();

    assert_eq!(
        plan,
        Plan::Fire {
            due: at("2026-10-26T09:00:00Z"),
            next: None,
        }
    );
}
