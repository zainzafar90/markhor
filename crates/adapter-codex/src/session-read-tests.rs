#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::ImportedRole;
use markhor_contract::session_store::{SessionError, SessionStore};

use crate::session_test_home::{CURRENT, IDS, ITEMS_ONLY, home, store, write_rollout};

#[test]
fn import_uses_event_messages_and_skips_tools_and_preambles() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 1);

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
    assert_eq!(
        texts,
        [
            (ImportedRole::User, "Rename the config loader"),
            (ImportedRole::Assistant, "Renamed it to load_settings."),
            (ImportedRole::User, "Also update the docs"),
            (ImportedRole::Assistant, "Docs updated."),
        ]
    );
}

#[test]
fn an_older_rollout_without_event_messages_imports_its_items() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], ITEMS_ONLY, 1);

    let id = NativeSessionId(IDS[0].to_owned());
    let tail = store(&home)
        .read(&id, std::slice::from_ref(&home.project))
        .unwrap();

    assert_eq!(tail.total, 2);
    assert_eq!(tail.title, "Why is the build slow?");
}

#[test]
fn import_refuses_another_folder_a_bad_id_and_a_missing_rollout() {
    let home = home();

    write_rollout(
        &home,
        &home.project.with_file_name("other"),
        IDS[0],
        CURRENT,
        1,
    );

    let store = store(&home);
    let folders = [home.project.clone()];
    let read = |id: &str| store.read(&NativeSessionId(id.to_owned()), &folders);

    assert!(matches!(read(IDS[0]), Err(SessionError::OtherFolder(_))));
    assert_eq!(read("x/../y"), Err(SessionError::InvalidId));
    assert_eq!(read(IDS[1]), Err(SessionError::NotFound));
}

#[test]
fn session_search_reports_incomplete_when_the_walk_budget_is_exhausted() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 1);

    for index in 0..16_385 {
        std::fs::write(home.root.join("sessions").join(format!("junk-{index}")), "").unwrap();
    }

    let result = store(&home).read(
        &NativeSessionId(IDS[0].to_owned()),
        std::slice::from_ref(&home.project),
    );

    assert!(
        matches!(result, Err(SessionError::Unreadable(ref reason)) if reason.contains("incomplete")),
        "a bounded search cannot prove absence: {result:?}"
    );
}

#[test]
fn session_search_can_read_a_found_session_despite_truncation() {
    let home = home();
    let path = write_rollout(&home, &home.project, IDS[0], CURRENT, 1);

    for index in 0..markhor_contract::session_store::SOURCE_FILE_CAP {
        std::fs::write(
            path.with_file_name(format!("rollout-0000-{index}.jsonl")),
            "",
        )
        .unwrap();
    }

    assert!(crate::session_walk::rollouts(&home.root).unwrap().1);

    let tail = store(&home)
        .read(
            &NativeSessionId(IDS[0].to_owned()),
            std::slice::from_ref(&home.project),
        )
        .unwrap();

    assert_eq!(tail.path, path);
    assert_eq!(tail.total, 4);
}
