use markhor_contract::background_task::{
    BackgroundTask, BackgroundTaskKind, BackgroundTasksUpdate,
};

use super::*;
use crate::ffi::ffi_records_chat::TaskKind;
use crate::inbox::inbox_kit::chat;

const NOW: u64 = 1_800_000_000_000;
const MINUTE: u64 = 60_000;

fn line(id: &str) -> TaskLine {
    TaskLine {
        id: id.into(),
        kind: TaskKind::Command,
        description: id.into(),
    }
}

fn live(ids: &[&str]) -> LiveTasks {
    LiveTasks::from(BackgroundTasksUpdate {
        conversation_id: markhor_contract::ids::ConversationId::new_v7(),
        awake: false,
        total: u32::try_from(ids.len()).unwrap_or(0),
        tasks: ids
            .iter()
            .map(|id| BackgroundTask {
                id: (*id).into(),
                kind: BackgroundTaskKind::Command,
                description: (*id).into(),
            })
            .collect(),
    })
}

#[test]
fn the_wake_up_reads_in_minutes_then_hours_then_due() {
    assert_eq!(wakes_in_label(NOW + 12 * MINUTE, NOW), "Wakes in 12 min");
    assert_eq!(wakes_in_label(NOW + 10_000, NOW), "Wakes in 1 min");
    assert_eq!(wakes_in_label(NOW + 60 * MINUTE, NOW), "Wakes in 1 h");
    assert_eq!(
        wakes_in_label(NOW + 95 * MINUTE, NOW),
        "Wakes in 1 h 35 min"
    );
    assert_eq!(wakes_in_label(NOW - 1, NOW), "Wake-up due");
    assert_eq!(wakes_in_label(NOW, NOW), "Wake-up due");
}

#[test]
fn the_wake_up_leaves_the_running_count() {
    assert_eq!(running_of(&[line("a"), line(WAKEUP_TASK_ID)], 2), 1);
    assert_eq!(running_of(&[line(WAKEUP_TASK_ID)], 1), 0);
    assert_eq!(running_of(&[], 0), 0);
}

#[test]
fn the_time_follows_the_list_and_older_servers_omit_it() {
    let mut waiting = chat(1);

    assert_eq!(wakeup_of(&waiting, None), None);

    waiting.wakeup_at = Some(5_000);

    assert_eq!(wakeup_of(&waiting, None), Some(5_000));
    assert_eq!(
        wakeup_of(&waiting, Some(&live(&["a", WAKEUP_TASK_ID]))),
        Some(5_000)
    );
    assert_eq!(wakeup_of(&waiting, Some(&live(&["a"]))), None);
}
