use zenro_contract::schedule_plan::Schedule;

use crate::op_error::OpError;
use crate::schedule::task_row::TaskRow;
use crate::schedule::time::{latest_due, next_due, parse_zone};

/* what a due task does once it is noticed */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Fire {
        due: i64,
        next: Option<i64>,
    },
    Miss {
        due: i64,
        late_minutes: i64,
        next: Option<i64>,
    },
}

/* one run per task, however long the gap */
pub fn plan_fire(task: &TaskRow, now: i64) -> Result<Plan, OpError> {
    let zone = parse_zone(&task.time_zone)?;
    let due = latest_due(&task.schedule, &zone, task.anchor_at, now)?.ok_or_else(|| {
        OpError::Persistence(format!("task {} is due but has no due time", task.task_id))
    })?;
    let next = next_due(&task.schedule, &zone, task.anchor_at, now)?;
    let late = now - due;
    let allowed = i64::from(task.catch_up_minutes) * 60;

    /* an every task re-anchors to its grid and always runs */
    if matches!(task.schedule, Schedule::Every { .. }) || late <= allowed {
        return Ok(Plan::Fire { due, next });
    }

    Ok(Plan::Miss {
        due,
        late_minutes: late / 60,
        next,
    })
}

#[cfg(test)]
#[path = "schedule-fire-plan-tests.rs"]
mod tests;
