use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_run::ScheduleRunView;
use markhor_contract::schedule_task::ScheduleTaskView;

use crate::op_error::OpError;
use crate::schedule::run_row::{list_runs, live_run_view};
use crate::schedule::task_row::{all_tasks, task_view};
use crate::store::handle::Store;

/* each task with its newest run */
pub async fn list_tasks_view(store: &Store) -> Result<Vec<ScheduleTaskView>, OpError> {
    store
        .read(|conn| {
            all_tasks(conn)?
                .iter()
                .map(|row| task_view(conn, row))
                .collect()
        })
        .await
}

pub async fn list_runs_view(
    store: &Store,
    task_id: ScheduleTaskId,
    limit: u32,
) -> Result<Vec<ScheduleRunView>, OpError> {
    store
        .read(move |conn| {
            list_runs(conn, task_id, limit)?
                .iter()
                .map(|run| live_run_view(conn, run))
                .collect()
        })
        .await
}
