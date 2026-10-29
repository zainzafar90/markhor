use std::cell::Cell;

use crate::chat::chat_delivery_kit::{command, down, rig};
use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_wipe::retry_once;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::RowBody;

#[tokio::test(start_paused = true)]
async fn an_open_handle_returns_no_rows_after_unpair() {
    let rig = rig(|_, _| down());
    let handle = ChatHandle {
        ctx: rig.ctx.clone(),
    };

    rig.ctx
        .lock()
        .rows
        .push("k", RowBody::Notice { text: "old".into() });
    assert_eq!(handle.row_keys().len(), 1);

    rig.session.forget().unwrap();

    assert!(handle.row_keys().is_empty());
    assert!(handle.row("k".into()).is_none());
    assert!(handle.rows(vec!["k".into()]).is_empty());
    assert!(handle.rows_since(1).keys.is_empty());
    assert!(rig.ctx.lock().live.pending.is_empty());
}

#[tokio::test(start_paused = true)]
async fn temp_files_go_with_the_wipe() {
    let rig = rig(|_, _| down());
    let dir = rig.dir.path();

    rig.ctx.queue_pending(command("x")).unwrap();
    for name in ["drafts.json.tmp", "outbox.json.tmp", "inbox-cache.json.tmp"] {
        std::fs::write(dir.join(name), "partial").unwrap();
    }

    rig.session.forget().unwrap();

    let left: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();

    assert!(left.is_empty(), "{left:?}");
}

#[tokio::test(start_paused = true)]
async fn a_failed_delete_is_reported_not_swallowed() {
    let rig = rig(|_, _| down());
    let stuck = rig.dir.path().join("outbox.json");

    std::fs::create_dir(&stuck).unwrap();
    std::fs::write(stuck.join("keep"), "x").unwrap();

    assert!(rig.session.forget().is_err());
}

#[test]
fn a_failed_wipe_is_tried_once_more() {
    let calls = Cell::new(0);
    let result = retry_once("test", || {
        calls.set(calls.get() + 1);

        if calls.get() == 1 {
            return Err(CoreError::internal("first"));
        }

        Ok(())
    });

    assert!(result.is_ok());
    assert_eq!(calls.get(), 2);
    assert!(retry_once("test", || Err(CoreError::internal("always"))).is_err());
}
