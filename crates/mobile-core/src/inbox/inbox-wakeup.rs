use markhor_contract::block::ConversationSummary;

use crate::ffi::ffi_records_chat::TaskLine;
use crate::inbox::inbox_background::LiveTasks;

/* the agent's own wake-up, listed after its tasks */
pub const WAKEUP_TASK_ID: &str = "scheduled-wakeup";

const MINUTE_MS: u64 = 60_000;

/* tasks that run now: a wake-up only waits */
pub fn running_of(lines: &[TaskLine], total: u32) -> u32 {
    let waits = lines
        .iter()
        .filter(|line| line.id == WAKEUP_TASK_ID)
        .count();

    total.saturating_sub(u32::try_from(waits).unwrap_or(u32::MAX))
}

/* its time rides the list, so a live list without it drops it */
pub fn wakeup_of(chat: &ConversationSummary, live: Option<&LiveTasks>) -> Option<u64> {
    let listed = live.is_none_or(|live| live.tasks.iter().any(|task| task.id == WAKEUP_TASK_ID));

    chat.wakeup_at.filter(|_| listed)
}

/* mirrors web wakesInLabel; past due reads "Wake-up due" */
#[uniffi::export]
pub fn wakes_in_label(due_ms: u64, now_ms: u64) -> String {
    let minutes = due_ms.saturating_sub(now_ms).div_ceil(MINUTE_MS);

    if minutes == 0 {
        return "Wake-up due".to_owned();
    }

    if minutes < 60 {
        return format!("Wakes in {minutes} min");
    }

    match (minutes / 60, minutes % 60) {
        (hours, 0) => format!("Wakes in {hours} h"),
        (hours, rest) => format!("Wakes in {hours} h {rest} min"),
    }
}

#[cfg(test)]
#[path = "inbox-wakeup-tests.rs"]
mod tests;
