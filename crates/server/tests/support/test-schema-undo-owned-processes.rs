use markhor_server::V_OWNED_PROCESSES;
use rusqlite::Connection;

/* the version before: three stores for one fact */
pub fn undo_owned_processes(conn: &Connection) {
    conn.execute_batch(&format!(
        "CREATE TABLE shared_processes (
             process_group INTEGER NOT NULL CHECK (process_group > 1),
             start_marker TEXT NOT NULL CHECK (start_marker <> ''),
             harness TEXT NOT NULL,
             PRIMARY KEY (process_group, start_marker)
         );
         CREATE TABLE terminal_groups (
             process_group INTEGER NOT NULL CHECK (process_group > 1),
             start_marker TEXT NOT NULL,
             PRIMARY KEY (process_group, start_marker)
         ) WITHOUT ROWID;
         ALTER TABLE script_runs ADD COLUMN process_group INTEGER CHECK (process_group > 1);
         ALTER TABLE script_runs ADD COLUMN start_marker TEXT;
         INSERT INTO shared_processes (process_group, start_marker, harness)
         SELECT process_group, start_marker, owner FROM owned_processes WHERE kind = 'shared';
         INSERT INTO terminal_groups (process_group, start_marker)
         SELECT process_group, start_marker FROM owned_processes WHERE kind = 'terminal';
         UPDATE script_runs SET (process_group, start_marker) = (
             SELECT process_group, start_marker FROM owned_processes
             WHERE kind = 'script' AND owner = script_runs.run_id)
         WHERE run_id IN (SELECT owner FROM owned_processes WHERE kind = 'script');
         DROP TABLE owned_processes;
         UPDATE environment SET schema_version = {};",
        V_OWNED_PROCESSES - 1
    ))
    .unwrap();
}
