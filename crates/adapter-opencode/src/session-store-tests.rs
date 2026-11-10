#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::ImportedRole;
use markhor_contract::session_store::{SessionError, SessionQuery, SessionStore};
use rusqlite::{Connection, params};

use crate::session_store::{OpenCodeSessions, default_db, is_session_id};

const SCHEMA: &str = "
CREATE TABLE session (id text PRIMARY KEY, project_id text NOT NULL, parent_id text,
  directory text NOT NULL, title text NOT NULL, time_created integer NOT NULL,
  time_updated integer NOT NULL);
CREATE TABLE message (id text PRIMARY KEY, session_id text NOT NULL,
  time_created integer NOT NULL, time_updated integer NOT NULL, data text NOT NULL);
CREATE TABLE part (id text PRIMARY KEY, message_id text NOT NULL, session_id text NOT NULL,
  time_created integer NOT NULL, time_updated integer NOT NULL, data text NOT NULL);";

pub(crate) struct Fixture {
    _dir: tempfile::TempDir,
    pub(crate) project: PathBuf,
    pub(crate) db: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let base = std::fs::canonicalize(dir.path()).unwrap();
    let project = base.join("app");

    std::fs::create_dir_all(&project).unwrap();

    let db = base.join("opencode.db");

    Connection::open(&db)
        .unwrap()
        .execute_batch(SCHEMA)
        .unwrap();

    Fixture {
        _dir: dir,
        project,
        db,
    }
}

pub(crate) fn session(
    fx: &Fixture,
    id: &str,
    parent: Option<&str>,
    dir: &Path,
    title: &str,
    at: i64,
) {
    Connection::open(&fx.db)
        .unwrap()
        .execute(
            "INSERT INTO session VALUES (?1, 'p', ?2, ?3, ?4, ?5, ?5)",
            params![id, parent, dir.to_string_lossy(), title, at],
        )
        .unwrap();
}

fn say(fx: &Fixture, id: &str, n: i64, role: &str, part: &str) {
    let conn = Connection::open(&fx.db).unwrap();
    let message = format!("m{id}{n}");
    let data = format!("{{\"role\":\"{role}\"}}");

    conn.execute(
        "INSERT INTO message VALUES (?1, ?2, ?3, ?3, ?4)",
        params![message, id, n, data],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO part VALUES (?1, ?2, ?3, ?4, ?4, ?5)",
        params![format!("p{message}"), message, id, n, part],
    )
    .unwrap();
}

fn text(body: &str) -> String {
    format!("{{\"type\":\"text\",\"text\":\"{body}\"}}")
}

pub(crate) fn store(fx: &Fixture) -> OpenCodeSessions {
    OpenCodeSessions {
        db: Some(fx.db.clone()),
    }
}

pub(crate) fn query(fx: &Fixture, limit: usize) -> SessionQuery {
    SessionQuery {
        folders: vec![fx.project.clone()],
        limit,
        after: None,
        now_ms: 0,
    }
}

pub(crate) fn seeded() -> Fixture {
    let fx = fixture();
    let other = fx.project.parent().unwrap().join("site");

    session(&fx, "ses_one", None, &fx.project, "Fix login", 100);
    session(&fx, "ses_two", None, &fx.project, "New session - 2026", 200);
    session(&fx, "ses_kid", Some("ses_one"), &fx.project, "sub", 300);
    session(&fx, "ses_far", None, &other, "Elsewhere", 400);
    say(&fx, "ses_one", 1, "user", &text("hello"));
    say(&fx, "ses_one", 2, "assistant", &text("hi there"));
    say(&fx, "ses_one", 3, "assistant", "{\"type\":\"tool\"}");
    say(
        &fx,
        "ses_two",
        1,
        "user",
        "{\"type\":\"text\",\"text\":\"ignore\",\"synthetic\":true}",
    );
    say(&fx, "ses_two", 2, "user", &text("real ask"));

    fx
}

#[test]
fn list_keeps_this_folders_top_level_sessions_newest_first() {
    let fx = seeded();
    let page = store(&fx).list(&query(&fx, 10)).unwrap();
    let ids: Vec<&str> = page
        .sessions
        .iter()
        .map(|row| row.native_session_id.0.as_str())
        .collect();

    assert_eq!(ids, ["ses_two", "ses_one"]);
    assert_eq!(page.sessions[0].title, "real ask");
    assert_eq!(page.sessions[1].title, "Fix login");
    assert!(page.next.is_none());
}

#[test]
fn list_pages_with_a_cursor() {
    let fx = seeded();
    let first = store(&fx).list(&query(&fx, 1)).unwrap();
    let mut next = query(&fx, 1);

    next.after = first.next.clone();

    let second = store(&fx).list(&next).unwrap();

    assert_eq!(second.sessions[0].native_session_id.0, "ses_one");
    assert!(second.next.is_none());
}

#[test]
fn read_joins_text_parts_and_skips_tools_and_synthetic() {
    let fx = seeded();
    let tail = store(&fx)
        .read(
            &NativeSessionId("ses_one".to_owned()),
            std::slice::from_ref(&fx.project),
        )
        .unwrap();

    assert_eq!(tail.total, 2);
    assert_eq!(tail.messages[0].role, ImportedRole::User);
    assert_eq!(tail.messages[1].text, "hi there");
    assert_eq!(tail.path, fx.db);
}

#[test]
fn read_refuses_other_folders_children_bad_ids_and_unknown_ids() {
    let fx = seeded();
    let read = |id: &str| {
        store(&fx).read(
            &NativeSessionId(id.to_owned()),
            std::slice::from_ref(&fx.project),
        )
    };

    assert!(matches!(read("ses_far"), Err(SessionError::OtherFolder(_))));
    assert_eq!(read("ses_kid").unwrap_err(), SessionError::NotFound);
    assert_eq!(read("ses_nope").unwrap_err(), SessionError::NotFound);
    assert_eq!(read("../x").unwrap_err(), SessionError::InvalidId);
}

#[test]
fn scan_groups_top_level_sessions_by_folder() {
    let fx = seeded();
    let scan = store(&fx).scan_folders().unwrap();
    let rows: Vec<(&str, u64)> = scan
        .folders
        .iter()
        .map(|f| (f.path.as_str(), f.sessions))
        .collect();

    assert_eq!(rows.len(), 2);
    assert!(rows.contains(&(fx.project.to_str().unwrap(), 2)));
}

#[test]
fn missing_or_garbage_store_is_an_empty_list() {
    let fx = fixture();
    let missing = OpenCodeSessions {
        db: Some(fx.db.with_file_name("nope.db")),
    };

    assert!(missing.list(&query(&fx, 5)).unwrap().sessions.is_empty());
    assert!(missing.scan_folders().unwrap().folders.is_empty());

    std::fs::write(&fx.db, "not a database at all, just text").unwrap();

    assert!(store(&fx).list(&query(&fx, 5)).unwrap().sessions.is_empty());
}

#[test]
fn reading_never_changes_the_store() {
    let fx = seeded();
    let before = std::fs::read(&fx.db).unwrap();

    store(&fx).list(&query(&fx, 10)).unwrap();
    store(&fx)
        .read(
            &NativeSessionId("ses_one".to_owned()),
            std::slice::from_ref(&fx.project),
        )
        .unwrap();

    assert_eq!(std::fs::read(&fx.db).unwrap(), before);
}

#[test]
fn ids_and_default_path() {
    assert!(is_session_id("ses_AbC123"));
    assert!(!is_session_id("ses_"));
    assert!(!is_session_id("ses_a/b"));
    assert!(!is_session_id("0195d1c6-3b3a"));
    assert_eq!(
        default_db(None, Some("/h".into())),
        Some(PathBuf::from("/h/.local/share/opencode/opencode.db"))
    );
    assert_eq!(
        default_db(Some("/x".into()), Some("/h".into())),
        Some(PathBuf::from("/x/opencode/opencode.db"))
    );
}
