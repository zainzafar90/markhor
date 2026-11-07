#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use rusqlite::params;

use super::{MCP_STATES_SQL, newest_per_server, snapshot_reports};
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
