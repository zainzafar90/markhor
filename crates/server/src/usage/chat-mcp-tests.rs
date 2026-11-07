#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use rusqlite::params;

use rusqlite::Connection;

use super::{
    MCP_STATES_SQL, Reported, chat_mcp_reports, display_servers, newest_per_server, reported_by,
    snapshot_reports,
};
use crate::store::open::open_writer;

fn server(name: &str, state: McpConnection) -> McpServerState {
    McpServerState {
        name: name.to_owned(),
        state,
    }
}

#[test]
fn no_reports_is_an_empty_list() {
    assert!(newest_per_server(Vec::new()).is_empty());
}

#[test]
fn the_newest_report_per_server_wins_and_names_sort() {
    let newest_first = vec![
        server("linear", McpConnection::Connected),
        server("github", McpConnection::Failed),
        server("linear", McpConnection::NeedsAuth),
        server("github", McpConnection::Connected),
    ];

    assert_eq!(
        newest_per_server(newest_first),
        vec![
            server("github", McpConnection::Failed),
            server("linear", McpConnection::Connected),
        ]
    );
}

#[test]
fn removed_servers_drop_out_of_the_list() {
    let newest_first = vec![
        server("linear", McpConnection::Removed),
        server("github", McpConnection::Connected),
        server("linear", McpConnection::Connected),
    ];

    assert_eq!(
        newest_per_server(newest_first),
        vec![server("github", McpConnection::Connected)]
    );
}

#[test]
fn a_snapshot_removes_known_servers_it_omits() {
    let known = vec![
        server("github", McpConnection::Connected),
        server("linear", McpConnection::Connected),
    ];
    let snapshot = vec![server("github", McpConnection::Failed)];

    assert_eq!(
        snapshot_reports(known, snapshot),
        vec![
            server("github", McpConnection::Failed),
            server("linear", McpConnection::Removed),
        ]
    );
    assert!(snapshot_reports(Vec::new(), Vec::new()).is_empty());
}

#[test]
fn mcp_reads_use_the_chat_index() {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.sqlite3")).unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {MCP_STATES_SQL}"))
        .unwrap();
    let plan = statement
        .query_map(params!["conversation"], |row| row.get::<_, String>(3))
        .unwrap()
        .map(|row| row.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    assert!(!plan.contains("SCAN"), "{plan}");
    assert!(plan.contains("journal_mcp_by_chat"), "{plan}");
}

fn reported(name: &str, state: McpConnection, harness: Option<&str>) -> Reported {
    Reported {
        server: server(name, state),
        harness: harness.map(str::to_owned),
    }
}

#[test]
fn a_snapshot_only_sees_servers_its_own_harness_reported() {
    let newest_first = vec![
        reported("codex-docs", McpConnection::Connected, Some("codex")),
        reported("github", McpConnection::Connected, Some("claude")),
        reported("old", McpConnection::Connected, None),
    ];

    assert_eq!(
        reported_by(newest_first, Some("claude")),
        vec![
            server("github", McpConnection::Connected),
            server("old", McpConnection::Connected),
        ]
    );
}

#[test]
fn one_harness_removing_a_name_keeps_the_others_server() {
    let newest_first = vec![
        reported("github", McpConnection::Removed, Some("opencode")),
        reported("github", McpConnection::Failed, Some("claude")),
        reported("github", McpConnection::Connected, Some("opencode")),
    ];

    assert_eq!(
        reported_by(newest_first.clone(), Some("claude")),
        vec![server("github", McpConnection::Failed)]
    );
    assert!(reported_by(newest_first.clone(), Some("opencode")).is_empty());
    assert_eq!(
        display_servers(newest_first),
        vec![server("github", McpConnection::Failed)]
    );
}

#[test]
fn a_shared_name_shows_one_row_with_the_newest_state() {
    let newest_first = vec![
        reported("github", McpConnection::NeedsAuth, Some("codex")),
        reported("github", McpConnection::Connected, Some("claude")),
    ];

    assert_eq!(
        display_servers(newest_first),
        vec![server("github", McpConnection::NeedsAuth)]
    );
}

#[test]
fn reports_carry_the_harness_of_their_run() {
    let conn = Connection::open_in_memory().unwrap();
    let id = markhor_contract::ids::ConversationId::new_v7();

    conn.execute_batch(
        "CREATE TABLE journal (seq INTEGER, conversation_id TEXT, run_id TEXT, type TEXT, envelope TEXT);
         CREATE TABLE run_dispatches (run_id TEXT, harness TEXT);
         INSERT INTO run_dispatches VALUES ('r1', 'codex');",
    )
    .unwrap();

    for (seq, run, name, state) in [(1, "r1", "docs", "connected"), (2, "r0", "old", "failed")] {
        let envelope = format!(r#"{{"data":{{"name":"{name}","state":"{state}"}}}}"#);

        conn.execute(
            "INSERT INTO journal VALUES (?1, ?2, ?3, 'run.mcp_server', ?4)",
            rusqlite::params![seq, id.to_string(), run, envelope],
        )
        .unwrap();
    }

    assert_eq!(
        chat_mcp_reports(&conn, id).unwrap(),
        vec![
            reported("old", McpConnection::Failed, None),
            reported("docs", McpConnection::Connected, Some("codex")),
        ]
    );
}
