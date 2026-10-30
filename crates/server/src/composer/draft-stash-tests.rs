use markhor_contract::draft_stash::SaveStash;
use markhor_contract::ids::StashId;
use rusqlite::Connection;

use super::*;
use crate::store::schema_stash::{STASH_DDL, STASH_RESTORES_DDL};

fn stash() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(STASH_DDL).unwrap();
    conn.execute_batch(STASH_RESTORES_DDL).unwrap();
    conn
}

fn body(text: &str) -> SaveStash {
    SaveStash {
        stash_id: StashId::new_v7(),
        text: text.to_owned(),
    }
}

#[test]
fn the_list_is_newest_first_with_a_short_preview_and_byte_size() {
    let conn = stash();
    let long = "é".repeat(300);

    save_stash(&conn, &body("first"), None).unwrap();
    save_stash(&conn, &body(&long), None).unwrap();

    let list = list_stash(&conn).unwrap();

    assert_eq!(list[0].preview.chars().count(), 200);
    assert_eq!(list[0].bytes, 600);
    assert_eq!(list[1].preview, "first");
}

#[test]
fn a_full_stash_drops_only_the_approved_oldest_draft() {
    let conn = stash();

    for at in 0..STASH_LIMIT {
        save_stash(&conn, &body(&format!("draft {at}")), None).unwrap();
    }

    let oldest = list_stash(&conn).unwrap().last().unwrap().stash_id;
    let saved = save_stash(&conn, &body("newest"), Some(oldest)).unwrap();
    let list = list_stash(&conn).unwrap();

    assert_eq!(saved.dropped.map(|d| d.preview), Some("draft 0".to_owned()));
    assert_eq!(list.len(), usize::try_from(STASH_LIMIT).unwrap());
    assert_eq!(list[0].preview, "newest");
}

#[test]
fn a_retried_save_is_a_no_op_but_other_text_under_the_same_id_is_refused() {
    let conn = stash();
    let first = body("same");

    save_stash(&conn, &first, None).unwrap();

    let again = save_stash(&conn, &first, None).unwrap();
    let clash = SaveStash {
        text: "other".to_owned(),
        ..first
    };

    assert_eq!(again.dropped, None);
    assert_eq!(list_stash(&conn).unwrap().len(), 1);
    assert!(save_stash(&conn, &clash, None).is_err());
}

#[test]
fn take_returns_the_text_once_so_a_second_device_hears_already_restored() {
    let conn = stash();
    let saved = save_stash(&conn, &body("park this"), None).unwrap();
    let id = saved.entry.stash_id;

    assert_eq!(take_stash(&conn, id, Uuid::now_v7()).unwrap(), "park this");
    assert_eq!(
        take_stash(&conn, id, Uuid::now_v7()).unwrap_err().code(),
        markhor_contract::reply::ErrorCode::NotFound
    );
    assert!(remove_stash(&conn, id).is_err());
}

#[test]
fn an_acknowledged_restore_deletes_its_receipt_so_no_restored_text_lingers() {
    let conn = stash();
    let id = save_stash(&conn, &body("park this"), None)
        .unwrap()
        .entry
        .stash_id;
    let request = Uuid::now_v7();

    take_stash(&conn, id, request).unwrap();
    acknowledge_stash(&conn, id, request).unwrap();
    acknowledge_stash(&conn, id, request).unwrap();

    let receipts: i64 = conn
        .query_row("SELECT COUNT(*) FROM draft_stash_restores", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(receipts, 0);
}

#[test]
fn empty_nul_and_oversized_drafts_are_refused_whole_never_cut() {
    let conn = stash();
    let big = "a".repeat(MAX_STASH_BYTES + 1);

    for text in ["", "  \n ", "a\0b", big.as_str()] {
        assert!(save_stash(&conn, &body(text), None).is_err());
    }

    assert!(save_stash(&conn, &body(&"a".repeat(MAX_STASH_BYTES)), None).is_ok());
}
