#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::ids::ProjectId;
use markhor_contract::project_icon::{ICON_FILE_MAX_BYTES, IconChoice};
use rusqlite::Connection;

use super::{check_icon, icon_of, live_icons, store_icon};
use crate::files::real_tempdir::real_tempdir;
use crate::store::open::open_writer;

const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

fn emoji(text: &str) -> IconChoice {
    IconChoice::Emoji {
        emoji: text.to_owned(),
    }
}

fn file(path: &str) -> IconChoice {
    IconChoice::File {
        path: path.to_owned(),
    }
}

fn store(dir: &std::path::Path) -> Connection {
    open_writer(&dir.join("markhor.sqlite3")).unwrap().0
}

fn add_project(conn: &Connection, id: ProjectId, removed: bool) {
    conn.execute(
        "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at, removed_at)
         VALUES (?1, 'p', ?2, 'fake', 't', 't', ?3)",
        rusqlite::params![id.to_string(), format!("/tmp/{id}"), removed.then_some("t")],
    )
    .unwrap();
}

#[test]
fn only_a_short_emoji_passes() {
    let root = real_tempdir();

    for good in ["🦌", "🧑‍💻", "🇵🇰"] {
        assert!(check_icon(root.path(), &emoji(good)).is_ok(), "{good}");
    }

    for bad in ["", "a", " 🦌", "🦌🦌🦌🦌🦌🦌🦌🦌🦌", "<b>"] {
        assert!(check_icon(root.path(), &emoji(bad)).is_err(), "{bad}");
    }
}

#[test]
fn a_repo_file_must_be_a_small_real_image_inside_the_folder() {
    let root = real_tempdir();

    std::fs::write(root.path().join("logo.png"), PNG).unwrap();
    std::fs::write(root.path().join("notes.png"), "not an image").unwrap();

    let mut big = PNG.to_vec();

    big.resize(ICON_FILE_MAX_BYTES as usize + 1, 0);
    std::fs::write(root.path().join("big.png"), big).unwrap();

    assert!(check_icon(root.path(), &file("logo.png")).is_ok());
    assert!(check_icon(root.path(), &file("notes.png")).is_err());
    assert!(check_icon(root.path(), &file("big.png")).is_err());
    assert!(check_icon(root.path(), &file("../logo.png")).is_err());
    assert!(check_icon(root.path(), &file("/etc/hosts")).is_err());
}

#[test]
fn a_choice_round_trips_clears_and_hides_removed_projects() {
    let dir = real_tempdir();
    let conn = store(dir.path());
    let (live, gone) = (ProjectId::new_v7(), ProjectId::new_v7());

    add_project(&conn, live, false);
    add_project(&conn, gone, true);
    store_icon(&conn, live, Some(&emoji("🦌"))).unwrap();
    store_icon(&conn, gone, Some(&emoji("🐍"))).unwrap();

    assert_eq!(icon_of(&conn, live).unwrap(), Some(emoji("🦌")));

    let listed = live_icons(&conn).unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].project_id, live);

    store_icon(&conn, live, None).unwrap();

    assert_eq!(icon_of(&conn, live).unwrap(), None);
}
