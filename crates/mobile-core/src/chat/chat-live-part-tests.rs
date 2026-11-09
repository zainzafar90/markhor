use std::sync::Arc;

use crate::chat::chat_delivery_kit::{down, rig};
use crate::chat::chat_live_part::PartFile;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

const ATTACHMENT: &str = "01920000-0000-7000-8000-0000000000a1";

fn dest_in(rig: &crate::chat::chat_delivery_kit::Rig, text: Option<&str>) -> String {
    let dest = rig.dir.path().join("saved.txt");

    if let Some(text) = text {
        std::fs::write(&dest, text).unwrap();
    }

    dest.to_str().unwrap().to_owned()
}

fn leftovers(rig: &crate::chat::chat_delivery_kit::Rig) -> Vec<String> {
    std::fs::read_dir(rig.dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".part"))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_failed_download_keeps_the_existing_destination_and_leaves_no_part_file() {
    let rig = rig(|_, _| down());
    let dest = dest_in(&rig, Some("precious"));

    assert!(rig.ctx.file_real(ATTACHMENT, &dest).await.is_err());
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "precious");
    assert!(leftovers(&rig).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_good_download_replaces_the_destination_in_one_rename() {
    let rig = rig(|_, _| down());
    let dest = dest_in(&rig, Some("old"));

    rig.session.install(Some(Arc::new(Transport::Stub(
        Stub::new(|_, _| down()).serving(b"new"),
    ))));
    rig.ctx.file_real(ATTACHMENT, &dest).await.unwrap();

    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "new");
    assert!(leftovers(&rig).is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_abandoned_part_file_deletes_itself() {
    let rig = rig(|_, _| down());
    let dest = dest_in(&rig, None);
    let mut part = PartFile::kept_in("", &dest).unwrap();

    part.write(b"half").unwrap();
    assert_eq!(leftovers(&rig).len(), 1);
    drop(part);

    assert!(leftovers(&rig).is_empty());
    assert!(!std::path::Path::new(&dest).exists());
}

#[tokio::test(start_paused = true)]
async fn a_download_to_another_folder_keeps_its_part_in_the_cache_and_leaves_none() {
    let rig = rig(|_, _| down());
    let elsewhere = tempfile::tempdir().unwrap();
    let dest = elsewhere.path().join("saved.png");
    let dest = dest.to_str().unwrap().to_owned();

    rig.session.install(Some(Arc::new(Transport::Stub(
        Stub::new(|_, _| down()).serving(b"new"),
    ))));
    rig.ctx.file_real(ATTACHMENT, &dest).await.unwrap();

    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "new");
    assert!(leftovers(&rig).is_empty());
    assert_eq!(std::fs::read_dir(elsewhere.path()).unwrap().count(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_destination_with_a_full_length_name_still_downloads() {
    let rig = rig(|_, _| down());
    let dest = rig.dir.path().join("n".repeat(255));
    let dest = dest.to_str().unwrap().to_owned();

    rig.session.install(Some(Arc::new(Transport::Stub(
        Stub::new(|_, _| down()).serving(b"new"),
    ))));
    rig.ctx.file_real(ATTACHMENT, &dest).await.unwrap();

    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "new");
    assert!(leftovers(&rig).is_empty());
}
