use rusqlite::Connection;

/* v41: runs have no operation id and one run per task second */
pub fn undo_v42(conn: &Connection) {
    let duplicates: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM schedule_runs GROUP BY task_id, due_at HAVING COUNT(*) > 1)",
        [], |row| row.get(0),
    ).unwrap();

    assert!(!duplicates, "v41 cannot represent same-second runs");

    crate::support::schema_undo_shared_owner::undo_v43(conn);

    conn.execute_batch(
        "DROP TABLE pr_draft_clock;
         ALTER TABLE pr_drafts DROP COLUMN revision;
         ALTER TABLE schedule_runs RENAME TO schedule_runs_v42;
         CREATE TABLE schedule_runs (
             run_id TEXT PRIMARY KEY,
             task_id TEXT NOT NULL REFERENCES schedule_tasks (task_id),
             due_at INTEGER NOT NULL,
             state TEXT NOT NULL CHECK (state IN ('pending', 'queued', 'running', 'done',
                 'failed', 'skipped', 'missed')),
             reason TEXT,
             conversation_id TEXT,
             command_id TEXT UNIQUE,
             created_at INTEGER NOT NULL,
             ended_at INTEGER,
             UNIQUE (task_id, due_at),
             CHECK ((state IN ('done', 'failed', 'skipped', 'missed')) = (ended_at IS NOT NULL))
         );
         INSERT INTO schedule_runs
         SELECT run_id, task_id, due_at, state, reason, conversation_id, command_id, created_at,
             ended_at FROM schedule_runs_v42;
         DROP TABLE schedule_runs_v42;
         CREATE INDEX schedule_open_runs ON schedule_runs (state)
         WHERE state IN ('pending', 'queued', 'running');
         UPDATE environment SET schema_version = 41;",
    )
    .unwrap();
}
