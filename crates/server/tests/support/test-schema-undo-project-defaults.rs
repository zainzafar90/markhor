use markhor_server::V_PROJECT_DEFAULTS;
use rusqlite::Connection;

/* the version before: projects keep no chat defaults */
pub fn undo_project_defaults(conn: &Connection) {
    crate::support::schema_undo_run_end_seq::undo_run_end_seq(conn);

    conn.execute_batch(&format!(
        "ALTER TABLE projects DROP COLUMN default_acp_agent;
         ALTER TABLE projects DROP COLUMN default_account_id;
         UPDATE environment SET schema_version = {};",
        V_PROJECT_DEFAULTS - 1
    ))
    .unwrap();
}
