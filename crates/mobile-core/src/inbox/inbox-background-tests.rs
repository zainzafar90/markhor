use markhor_contract::background_task::{
    BackgroundTask, BackgroundTaskKind, BackgroundTasksUpdate,
};

use super::*;
use crate::inbox::inbox_kit::chat;

fn task(id: &str, kind: BackgroundTaskKind) -> BackgroundTask {
    BackgroundTask {
        id: id.into(),
        kind,
        description: format!("work {id}"),
    }
}

fn live(awake: bool, tasks: Vec<BackgroundTask>, total: u32) -> LiveTasks {
    LiveTasks::from(BackgroundTasksUpdate {
        conversation_id: markhor_contract::ids::ConversationId::new_v7(),
        awake,
        tasks,
        total,
    })
}

#[test]
fn a_summary_without_tasks_has_none() {
    let (lines, total) = tasks_of(&chat(1), None);

    assert!(lines.is_empty());
    assert_eq!(total, 0);
}

#[test]
fn the_summary_lists_tasks_and_its_count() {
    let mut summary = chat(1);
    summary.background_tasks = vec![task("a", BackgroundTaskKind::Command)];
    summary.background_task_count = 25;

    let (lines, total) = tasks_of(&summary, None);

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].kind, TaskKind::Command);
    assert_eq!(total, 25);
}

#[test]
fn a_count_below_the_list_is_lifted_to_the_list() {
    let mut summary = chat(1);
    summary.background_tasks = vec![
        task("a", BackgroundTaskKind::Agent),
        task("b", BackgroundTaskKind::Agent),
    ];

    assert_eq!(tasks_of(&summary, None).1, 2);
}

#[test]
fn the_live_event_wins_over_the_summary() {
    let mut summary = chat(1);
    summary.background_tasks = vec![task("old", BackgroundTaskKind::Command)];
    let event = live(false, vec![task("new", BackgroundTaskKind::Agent)], 3);

    let (lines, total) = tasks_of(&summary, Some(&event));

    assert_eq!(lines[0].id, "new");
    assert_eq!(lines[0].kind, TaskKind::Agent);
    assert_eq!(total, 3);
}

#[test]
fn an_empty_live_event_empties_the_list() {
    let mut summary = chat(1);
    summary.background_tasks = vec![task("old", BackgroundTaskKind::Command)];

    let (lines, total) = tasks_of(&summary, Some(&live(false, vec![], 0)));

    assert!(lines.is_empty());
    assert_eq!(total, 0);
}

#[test]
fn awake_turns_a_resting_chat_into_working_only() {
    let awake = live(true, vec![], 0);

    assert_eq!(
        status_when_awake(CardStatus::Idle, Some(&awake)),
        CardStatus::Working
    );
    assert_eq!(
        status_when_awake(CardStatus::Done, Some(&awake)),
        CardStatus::Working
    );
    assert_eq!(
        status_when_awake(CardStatus::NeedsYou, Some(&awake)),
        CardStatus::NeedsYou
    );
    assert_eq!(
        status_when_awake(CardStatus::Idle, Some(&live(false, vec![], 0))),
        CardStatus::Idle
    );
    assert_eq!(status_when_awake(CardStatus::Idle, None), CardStatus::Idle);
}
