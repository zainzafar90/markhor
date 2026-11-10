use super::*;
use crate::store::schema_scripts::SCRIPTS_DDL;
use crate::store::schema_shared::SHARED_PROCESSES_DDL;
use crate::store::schema_shared_owner::SHARED_OWNER_DDL;
use crate::store::schema_terminal::TERMINAL_GROUPS_DDL;

/* the three v64 stores, one clash, one blank */
fn v64_with_rows() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE conversations (conversation_id TEXT PRIMARY KEY);
         INSERT INTO conversations VALUES ('chat');",
    )
    .unwrap();

    for ddl in [
        SCRIPTS_DDL,
        SHARED_PROCESSES_DDL,
        SHARED_OWNER_DDL,
        TERMINAL_GROUPS_DDL,
    ] {
        conn.execute_batch(ddl).unwrap();
    }

    conn.execute_batch(
        "INSERT INTO shared_processes (process_group, start_marker, harness)
         VALUES (100, 'shared start', 'codex'), (101, 'updater start', 'codex update');
         INSERT INTO script_runs (run_id, conversation_id, name, command, trigger, status,
             process_group, start_marker, started_at)
         VALUES ('crashed', 'chat', 'dev', 'sleep', 'manual', 'running', 200, 'script start', 'now'),
             ('uncertain', 'chat', 'dev', 'sleep', 'manual', 'unknown', 300, 'clash', 'now'),
             ('finished', 'chat', 'dev', 'true', 'manual', 'succeeded', NULL, NULL, 'now');
         INSERT INTO terminal_groups (process_group, start_marker)
         VALUES (400, 'shell start'), (300, 'clash'), (500, '');",
    )
    .unwrap();

    conn
}

fn has(conn: &Connection, kind: &str, name: &str) -> bool {
    conn.query_row(
        "SELECT COUNT(*) > 0 FROM sqlite_schema WHERE type = ?1 AND name = ?2",
        [kind, name],
        |row| row.get(0),
    )
    .unwrap()
}

fn rows(conn: &Connection) -> Vec<(u32, String, String, Option<String>)> {
    let mut statement = conn
        .prepare(
            "SELECT process_group, start_marker, kind, owner FROM owned_processes
             ORDER BY process_group",
        )
        .unwrap();

    statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn row(
    group: u32,
    marker: &str,
    kind: &str,
    owner: Option<&str>,
) -> (u32, String, String, Option<String>) {
    (
        group,
        marker.to_owned(),
        kind.to_owned(),
        owner.map(str::to_owned),
    )
}

#[test]
fn every_provable_row_moves_to_one_table_and_the_old_stores_go() {
    let conn = v64_with_rows();

    add_owned_processes(&conn).unwrap();

    assert_eq!(
        rows(&conn),
        [
            row(100, "shared start", "shared", Some("codex")),
            row(101, "updater start", "shared", Some("codex update")),
            row(200, "script start", "script", Some("crashed")),
            row(300, "clash", "script", Some("uncertain")),
            row(400, "shell start", "terminal", None),
        ]
    );
    assert!(!has(&conn, "table", "shared_processes"));
    assert!(!has(&conn, "table", "terminal_groups"));
    assert!(!has_column(&conn, "script_runs", "process_group").unwrap());
    assert!(!has_column(&conn, "script_runs", "start_marker").unwrap());
}

#[test]
fn running_the_step_again_changes_nothing() {
    let conn = v64_with_rows();

    add_owned_processes(&conn).unwrap();

    let once = rows(&conn);

    add_owned_processes(&conn).unwrap();
    assert_eq!(rows(&conn), once);
}

#[test]
fn a_failed_copy_leaves_the_old_store_in_place() {
    let conn = v64_with_rows();

    conn.execute_batch("CREATE TABLE owned_processes (blocker TEXT);")
        .unwrap();

    assert!(add_owned_processes(&conn).is_err());
    assert!(has(&conn, "table", "shared_processes"));
}
