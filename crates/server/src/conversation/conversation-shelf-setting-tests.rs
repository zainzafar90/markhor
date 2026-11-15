#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

fn settings_table() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE server_settings (singleton INTEGER PRIMARY KEY, shelf_after TEXT,
            shelf_keep_open_prs INTEGER);
         INSERT INTO server_settings (singleton) VALUES (1);",
    )
    .unwrap();

    conn
}

#[test]
fn nothing_saved_reads_as_none() {
    assert_eq!(read_shelf_setting(&settings_table()).unwrap(), None);
}

#[test]
fn a_saved_value_reads_back_and_a_second_save_replaces_it() {
    let conn = settings_table();
    let never = ShelfSetting {
        after: ShelveAfter::Never,
        keep_open_prs: false,
    };

    write_shelf_setting(&conn, never).unwrap();
    assert_eq!(read_shelf_setting(&conn).unwrap(), Some(never));

    write_shelf_setting(&conn, ShelfSetting::default()).unwrap();
    assert_eq!(
        read_shelf_setting(&conn).unwrap(),
        Some(ShelfSetting::default())
    );
}

#[test]
fn a_stored_choice_nobody_knows_is_a_persistence_error() {
    let conn = settings_table();

    conn.execute("UPDATE server_settings SET shelf_after = '5'", [])
        .unwrap();

    assert!(read_shelf_setting(&conn).is_err());
}
