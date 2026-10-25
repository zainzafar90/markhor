#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use zenro_contract::session_import::SessionReadiness;
use zenro_contract::session_store::SessionStore;

use crate::session_test_home::{FIXTURE, IDS, home, query, store, write_session};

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
fn a_corrupt_file_is_greyed_and_an_empty_one_is_left_out() {
    let home = home();

    write_session(&home, &home.project, IDS[0], "garbage\nmore garbage\n", 1);
    write_session(&home, &home.project, IDS[1], "{\"type\":\"summary\"}\n", 2);
    write_session(&home, &home.project, "agent-1234", FIXTURE, 3);

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert!(matches!(
        rows[0].readiness,
        SessionReadiness::Unreadable { .. }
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
