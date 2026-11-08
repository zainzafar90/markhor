#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use markhor_contract::session_import::SessionReadiness;
use markhor_contract::session_store::SessionStore;

use crate::session_store::default_home;
use crate::session_test_home::{CURRENT, IDS, home, query, store, write_rollout};

#[test]
fn finder_files_at_every_date_level_leave_sessions_listable_and_readable() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 1);

    for level in [
        "sessions",
        "sessions/2026",
        "sessions/2026/10",
        "sessions/2026/10/20",
    ] {
        std::fs::write(home.root.join(level).join(".DS_Store"), "finder").unwrap();
    }

    let store = store(&home);
    let rows = store.list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].native_session_id.0, IDS[0]);
    assert_eq!(
        store
            .read(&rows[0].native_session_id, &[home.project])
            .unwrap()
            .total,
        4
    );
}

#[test]
fn skipping_finder_files_preserves_symlinked_date_folders() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 1);

    let month = home.root.join("sessions/2026/10");
    let archive = home.root.join("october");

    std::fs::rename(&month, &archive).unwrap();
    std::os::unix::fs::symlink(&archive, &month).unwrap();

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert_eq!(
        store(&home)
            .read(&rows[0].native_session_id, &[home.project])
            .unwrap()
            .total,
        4
    );
}

#[test]
fn codex_home_honours_the_env_and_expands_a_tilde() {
    let tilde = default_home(Some("~/alt".into()), Some("/h".into()));
    let plain = default_home(None, Some("/h".into()));

    assert_eq!(tilde, Some(PathBuf::from("/h/alt")));
    assert_eq!(plain, Some(PathBuf::from("/h/.codex")));
}

#[test]
fn an_unresolved_tilde_codex_home_is_skipped() {
    assert_eq!(default_home(Some("~/alt".into()), None), None);
    assert_eq!(
        default_home(Some("~".into()), Some("/h".into())),
        Some(PathBuf::from("/h"))
    );
}

#[test]
fn a_project_lists_its_rollouts_titled_by_the_first_typed_prompt() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 10);
    write_rollout(
        &home,
        &home.project.with_file_name("other"),
        IDS[1],
        CURRENT,
        5,
    );

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].native_session_id.0, IDS[0]);
    assert_eq!(rows[0].title, "Rename the config loader");
    assert_eq!(rows[0].readiness, SessionReadiness::Ready);
}

#[test]
fn a_subagent_rollout_is_not_a_session() {
    let home = home();
    let subagent = CURRENT.replace(r#""source":"cli""#, r#""source":{"subagent":"review"}"#);

    write_rollout(&home, &home.project, IDS[0], &subagent, 1);

    assert!(
        store(&home)
            .list(&query(&home, 50))
            .unwrap()
            .sessions
            .is_empty()
    );
}

#[test]
fn a_first_line_longer_than_the_head_still_finds_its_folder() {
    let home = home();
    let long = CURRENT.replace(
        r#""instructions":null"#,
        &format!(r#""instructions":"{}""#, "x".repeat(40_000)),
    );

    write_rollout(&home, &home.project, IDS[0], &long, 1);

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Imported session");
}

#[test]
fn an_unknown_format_for_this_folder_is_greyed() {
    let home = home();
    let body = format!("{{\"cwd\":\"{}\",\"weird\":", home.project.display());

    write_rollout(&home, &home.project, IDS[0], &format!("{body}\n"), 1);

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert!(matches!(
        rows[0].readiness,
        SessionReadiness::Unreadable { .. }
    ));
}

#[test]
fn pages_run_newest_first_and_continue_from_the_cursor() {
    let home = home();

    for (age, id) in IDS.iter().enumerate() {
        write_rollout(&home, &home.project, id, CURRENT, 100 + age as u64 * 10);
    }

    let store = store(&home);
    let first = store.list(&query(&home, 2)).unwrap();
    let mut next = query(&home, 2);

    next.after = first.next.clone();

    let second = store.list(&next).unwrap();

    assert_eq!(first.sessions[0].native_session_id.0, IDS[0]);
    assert_eq!(second.sessions.len(), 1);
    assert_eq!(second.sessions[0].native_session_id.0, IDS[2]);
}
