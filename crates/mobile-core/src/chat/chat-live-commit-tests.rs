use std::sync::Arc;
use std::time::Duration;

use crate::chat::chat_delivery_kit::{down, rig};
use crate::chat::chat_live_part::PartFile;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

fn synced(dest: &str) -> PartFile {
    let mut part = PartFile::kept_in("", dest).unwrap();

    part.write(b"new").unwrap();
    part.sync().unwrap();

    part
}

#[tokio::test(start_paused = true)]
async fn a_pairing_change_before_the_rename_keeps_the_destination() {
    let rig = rig(|_, _| down());
    let dest = rig.dir.path().join("saved.txt");
    let dest = dest.to_str().unwrap().to_owned();
    let transport = rig.ctx.pinned().unwrap();

    std::fs::write(&dest, "old").unwrap();
    rig.session
        .install(Some(Arc::new(Transport::Stub(Stub::new(|_, _| down())))));

    assert!(
        rig.ctx
            .commit_download(&transport, synced(&dest), &dest)
            .is_err()
    );
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "old");
}

#[tokio::test(start_paused = true)]
async fn the_rename_waits_for_the_session_lock() {
    let rig = rig(|_, _| down());
    let dest = rig.dir.path().join("saved.txt");
    let dest = dest.to_str().unwrap().to_owned();
    let transport = rig.ctx.pinned().unwrap();

    std::fs::write(&dest, "old").unwrap();

    let part = synced(&dest);
    let held = rig.session.lock();
    let ctx = Arc::clone(&rig.ctx);
    let target = dest.clone();
    let worker = std::thread::spawn(move || ctx.commit_download(&transport, part, &target));

    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "old");
    drop(held);
    worker.join().unwrap().unwrap();
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "new");
}
