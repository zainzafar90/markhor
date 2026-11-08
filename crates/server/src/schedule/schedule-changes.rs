use markhor_contract::event::Event;
use rusqlite::Connection;

use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* temp triggers catch every writer, roll back too */
const TRIGGERS_DDL: &str = "
CREATE TEMP TABLE schedule_changes (id INTEGER PRIMARY KEY);
CREATE TEMP TRIGGER schedule_task_added AFTER INSERT ON main.schedule_tasks
BEGIN INSERT INTO schedule_changes (id) VALUES (NULL); END;
CREATE TEMP TRIGGER schedule_task_edited AFTER UPDATE OF name, prompt, schedule, time_zone, target,
    target_conversation_id, enabled, version, anchor_at, next_due_at, paused_reason,
    catch_up_minutes, limit_guard_percent ON main.schedule_tasks
BEGIN INSERT INTO schedule_changes (id) VALUES (NULL); END;
CREATE TEMP TRIGGER schedule_task_removed AFTER DELETE ON main.schedule_tasks
BEGIN INSERT INTO schedule_changes (id) VALUES (NULL); END;
CREATE TEMP TRIGGER schedule_run_added AFTER INSERT ON main.schedule_runs
BEGIN INSERT INTO schedule_changes (id) VALUES (NULL); END;
CREATE TEMP TRIGGER schedule_run_moved AFTER UPDATE OF state, reason, conversation_id, command_id,
    ended_at ON main.schedule_runs
BEGIN INSERT INTO schedule_changes (id) VALUES (NULL); END;
CREATE TEMP TRIGGER schedule_run_removed AFTER DELETE ON main.schedule_runs
BEGIN INSERT INTO schedule_changes (id) VALUES (NULL); END;
";

/* writer connection only; readers never write */
pub fn watch_schedule(writer: &Connection) -> Result<(), OpError> {
    writer.execute_batch(TRIGGERS_DDL)?;

    Ok(())
}

/* one event however many rows moved */
pub fn journal_schedule_change(conn: &Connection, meta: EnvironmentMeta) -> Result<(), OpError> {
    let changed: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM temp.schedule_changes)",
        [],
        |row| row.get(0),
    )?;

    if !changed {
        return Ok(());
    }

    conn.execute("DELETE FROM temp.schedule_changes", [])?;
    append_project(conn, meta, &now(conn)?, Event::ScheduleChanged {})?;

    Ok(())
}
