#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_store::{SessionError, SessionStore};
use rusqlite::Connection;

use crate::session_schema::UNRECOGNISED;
use crate::session_store_tests::{query, seeded, store};

fn assert_unrecognised<T: std::fmt::Debug>(result: Result<T, SessionError>) {
    match result {
        Err(SessionError::Unreadable(message)) => assert_eq!(message, UNRECOGNISED),
        other => panic!("expected unrecognised format, got {other:?}"),
    }
}

#[test]
fn missing_column_is_a_typed_error_everywhere() {
    let fx = seeded();

    Connection::open(&fx.db)
        .unwrap()
        .execute_batch("ALTER TABLE session RENAME COLUMN directory TO cwd;")
        .unwrap();

    assert_unrecognised(store(&fx).list(&query(&fx, 5)));
    assert_unrecognised(store(&fx).scan_folders());
    assert_unrecognised(store(&fx).read(
        &NativeSessionId("ses_one".to_owned()),
        std::slice::from_ref(&fx.project),
    ));
}

#[test]
fn missing_table_is_a_typed_error() {
    let fx = seeded();

    Connection::open(&fx.db)
        .unwrap()
        .execute_batch("DROP TABLE part;")
        .unwrap();

    assert_unrecognised(store(&fx).list(&query(&fx, 5)));
}

#[test]
fn an_empty_database_is_not_recognised() {
    let fx = seeded();

    Connection::open(&fx.db)
        .unwrap()
        .execute_batch("DROP TABLE session; DROP TABLE message; DROP TABLE part;")
        .unwrap();

    assert_unrecognised(store(&fx).list(&query(&fx, 5)));
}

#[test]
fn account_tables_are_present_but_never_queried() {
    let fx = seeded();

    Connection::open(&fx.db)
        .unwrap()
        .execute_batch("CREATE TABLE account (id text, access_token text, refresh_token text);")
        .unwrap();

    assert_eq!(store(&fx).list(&query(&fx, 5)).unwrap().sessions.len(), 2);

    for source in [
        include_str!("session-sql.rs"),
        include_str!("session-schema.rs"),
    ] {
        let lower = source.to_lowercase();

        for banned in ["account", "auth", "credential", "token", "secret", "key"] {
            assert!(!lower.contains(banned), "sql source mentions {banned}");
        }
    }
}

#[test]
fn renamed_v2_session_table_is_not_recognised() {
    let fx = seeded();

    Connection::open(&fx.db)
        .unwrap()
        .execute_batch("ALTER TABLE session RENAME TO session_v2;")
        .unwrap();

    assert_unrecognised(store(&fx).list(&query(&fx, 5)));
}
