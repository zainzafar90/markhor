use rusqlite::Connection;

/* v42: one shared server row per harness, no retired sessions */
pub fn undo_v43(conn: &Connection) {
    crate::support::schema_undo_turns_covering::undo_v44(conn);
    conn.execute_batch(
        "DROP INDEX command_states_unknown;
         ALTER TABLE conversations DROP COLUMN retire_session;
         ALTER TABLE shared_processes RENAME TO shared_processes_v43;
         CREATE TABLE shared_processes (
             harness TEXT PRIMARY KEY,
             process_group INTEGER NOT NULL CHECK (process_group > 1),
             start_marker TEXT NOT NULL CHECK (start_marker <> '')
         );
         INSERT OR REPLACE INTO shared_processes (harness, process_group, start_marker)
         SELECT harness, process_group, start_marker FROM shared_processes_v43;
         DROP TABLE shared_processes_v43;
         UPDATE environment SET schema_version = 42;",
    )
    .unwrap();
}
