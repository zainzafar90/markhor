#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::{SessionReadiness, SessionRow};
use markhor_contract::session_store::{SessionError, SessionStore};

use crate::session_test_home::{FIXTURE, IDS, home, query, store, write_session};

fn greyed_out(row: &SessionRow) -> bool {
    matches!(row.readiness, SessionReadiness::Unreadable { .. })
}

#[test]
fn a_project_lists_only_sessions_recorded_in_its_folder() {
    let home = home();
    let elsewhere = home.project.with_file_name("other");

    write_session(&home, &home.project, IDS[0], FIXTURE, 10);
    write_session(&home, &elsewhere, IDS[1], FIXTURE, 5);

    let page = store(&home).list(&query(&home, 50)).unwrap();

    assert_eq!(page.sessions.len(), 1);
    assert_eq!(page.sessions[0].native_session_id.0, IDS[0]);
}

#[test]
fn a_symlinked_project_folder_finds_the_real_folders_sessions() {
    let home = home();
    let link = home.project.with_file_name("link");

    std::os::unix::fs::symlink(&home.project, &link).unwrap();
    write_session(&home, &home.project, IDS[0], FIXTURE, 10);

    let mut query = query(&home, 50);

    query.folders = vec![fs::canonicalize(&link).unwrap(), link];

    assert_eq!(store(&home).list(&query).unwrap().sessions.len(), 1);
}

#[test]
fn the_row_takes_the_agents_title_and_the_first_typed_prompt() {
    let home = home();

    write_session(&home, &home.project, IDS[0], FIXTURE, 1);

    let row = store(&home)
        .list(&query(&home, 50))
        .unwrap()
        .sessions
        .remove(0);

    assert_eq!(row.title, "Flaky login test");
    assert_eq!(row.preview.as_deref(), Some("Fix the flaky login test"));
    assert_eq!(row.readiness, SessionReadiness::Ready);
    assert!(row.maybe_open, "written a second ago");
}

#[test]
fn files_without_a_recorded_folder_are_listed_greyed_out() {
    let home = home();

    write_session(&home, &home.project, IDS[0], "garbage\nmore garbage\n", 1);
    write_session(&home, &home.project, IDS[1], "{\"type\":\"summary\"}\n", 2);
    write_session(&home, &home.project, "agent-1234", FIXTURE, 3);

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows.len(), 2, "agent files stay out");
    assert!(rows.iter().all(greyed_out));
}

#[test]
fn import_refuses_history_without_a_recorded_folder() {
    let home = home();
    let body = FIXTURE.replace("\"cwd\":\"__CWD__\",", "");

    write_session(&home, &home.project, IDS[0], &body, 1);

    let read = store(&home).read(&NativeSessionId(IDS[0].into()), &[home.project]);

    assert!(matches!(read, Err(SessionError::Unreadable(_))));
}

#[test]
fn a_colliding_folder_with_ownership_outside_the_head_cannot_leak_history() {
    let home = home();
    let first = home.project.join("a-b");
    let other = home.project.join("a/b");

    fs::create_dir_all(&first).unwrap();
    fs::create_dir_all(&other).unwrap();

    let body = format!(
        "{{\"type\":\"summary\",\"summary\":\"{}\"}}\n{FIXTURE}",
        "x".repeat(40_000)
    );

    write_session(&home, &other, IDS[0], &body, 1);

    let store = store(&home);
    let mut query = query(&home, 50);

    query.folders = vec![first.clone()];

    let rows = store.list(&query).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert!(rows.iter().all(greyed_out));
    assert_eq!(rows[0].title, "Imported session");
    assert_eq!(rows[0].preview, None);
    assert!(matches!(
        store.read(&NativeSessionId(IDS[0].into()), &[first]),
        Err(SessionError::Unreadable(_))
    ));
}

#[test]
fn a_recorded_folder_that_cannot_be_verified_cannot_authorize_import() {
    let home = home();
    let missing = home.project.join("missing");

    write_session(&home, &missing, IDS[0], FIXTURE, 1);

    let mut query = query(&home, 50);

    query.folders = vec![missing.clone()];

    let rows = store(&home).list(&query).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert!(rows.iter().all(greyed_out));
    assert!(matches!(
        store(&home).read(&NativeSessionId(IDS[0].into()), &[missing]),
        Err(SessionError::Unreadable(_))
    ));
}

#[test]
fn pages_run_newest_first_and_continue_from_the_cursor() {
    let home = home();

    for (age, id) in IDS.iter().enumerate() {
        write_session(&home, &home.project, id, FIXTURE, 100 + age as u64 * 10);
    }

    let store = store(&home);
    let first = store.list(&query(&home, 2)).unwrap();
    let mut next = query(&home, 2);

    next.after = first.next.clone();

    let second = store.list(&next).unwrap();

    assert_eq!(first.sessions[0].native_session_id.0, IDS[0]);
    assert_eq!(first.sessions.len(), 2);
    assert!(first.next.is_some());
    assert_eq!(second.sessions.len(), 1);
    assert_eq!(second.sessions[0].native_session_id.0, IDS[2]);
    assert!(second.next.is_none());
}
