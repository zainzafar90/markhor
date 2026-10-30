#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::ImportedRole;
use markhor_contract::session_store::{SessionError, SessionStore};

use crate::session_test_home::{FIXTURE, IDS, home, query, store, write_session};

#[test]
fn import_keeps_typed_prompts_and_replies_without_sidechains_or_tools() {
    let home = home();

    write_session(&home, &home.project, IDS[0], FIXTURE, 1);

    let id = NativeSessionId(IDS[0].to_owned());
    let tail = store(&home)
        .read(&id, std::slice::from_ref(&home.project))
        .unwrap();
    let texts: Vec<_> = tail
        .messages
        .iter()
        .map(|m| (m.role, m.text.as_str()))
        .collect();

    assert_eq!(tail.total, 4);
    assert_eq!(tail.title, "Flaky login test");
    assert_eq!(
        texts,
        [
            (
                ImportedRole::User,
                "Fix the flaky login test\nIt fails on CI"
            ),
            (
                ImportedRole::Assistant,
                "Looking at the test.\n\nThe test races the session cookie."
            ),
            (ImportedRole::User, "Now add a retry"),
            (ImportedRole::Assistant, "Added a retry."),
        ]
    );
}

#[test]
fn import_refuses_another_folder_a_bad_id_and_a_missing_session() {
    let home = home();
    let elsewhere = home.project.with_file_name("other");

    write_session(&home, &elsewhere, IDS[0], FIXTURE, 1);

    let store = store(&home);
    let folders = [home.project.clone()];
    let read = |id: &str| store.read(&NativeSessionId(id.to_owned()), &folders);

    assert!(matches!(read(IDS[0]), Err(SessionError::OtherFolder(_))));
    assert_eq!(read("../../etc/passwd"), Err(SessionError::InvalidId));
    assert_eq!(read(IDS[1]), Err(SessionError::NotFound));
}

#[test]
fn listing_and_import_work_on_a_read_only_tree() {
    let home = home();
    let path = write_session(&home, &home.project, IDS[0], FIXTURE, 1);
    let before = fs::read(&path).unwrap();
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let dir = path.parent().unwrap().to_owned();

    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();

    let store = store(&home);
    let listed = store.list(&query(&home, 50));
    let read = store.read(
        &NativeSessionId(IDS[0].to_owned()),
        std::slice::from_ref(&home.project),
    );

    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();

    assert_eq!(listed.unwrap().sessions.len(), 1);
    assert_eq!(read.unwrap().total, 4);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
}
