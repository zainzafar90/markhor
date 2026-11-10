use std::sync::Arc;

use markhor_contract::schedule_task::{ScheduleTaskList, ScheduleTaskView};

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_schedules::ScheduleRow;
use crate::session::session_core::Session;
use crate::wire::wire_api_schedules as schedules;

pub fn schedule_row(task: ScheduleTaskView) -> ScheduleRow {
    let last_result = task.last_run.map(|run| match run.reason {
        Some(reason) => format!("{}: {reason}", run.state.as_str()),
        None => run.state.as_str().to_owned(),
    });

    ScheduleRow {
        task_id: task.task_id.to_string(),
        name: task.name,
        enabled: task.enabled,
        next_due_at: task.next_due_at,
        paused_reason: task.paused_reason,
        last_result,
    }
}

pub fn schedule_rows(list: ScheduleTaskList) -> Vec<ScheduleRow> {
    list.tasks.into_iter().map(schedule_row).collect()
}

impl Session {
    pub async fn schedule_rows(
        self: &Arc<Self>,
        ticket: Option<&str>,
    ) -> Result<Vec<ScheduleRow>, CoreError> {
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, schedules::schedule_tasks(&transport).await)?;

        Ok(schedule_rows(reply))
    }
}
