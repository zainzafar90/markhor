use crate::cache::cache_outbox::{StoredFile, StoredSend};

fn file(name: &str) -> StoredFile {
    StoredFile {
        attachment_id: "a1".to_owned(),
        name: name.to_owned(),
        mime: "text/plain".to_owned(),
        is_image: false,
        size: 5,
    }
}

#[test]
fn an_old_file_entry_without_a_name_loads_as_unnamed() {
    let old: StoredFile = serde_json::from_str(r#"{"attachment_id":"a1"}"#).unwrap();

    assert_eq!(old.name, "attachment");
    assert!(old.is_unnamed());
}

#[test]
fn an_old_record_without_files_still_loads() {
    let item = StoredSend::new(
        "https://x".into(),
        "p".into(),
        "c".into(),
        crate::chat::chat_delivery_kit::command("hi"),
        vec![file("a.txt")],
    );
    let mut json: serde_json::Value = serde_json::to_value(&item).unwrap();

    json.as_object_mut().unwrap().remove("files");

    let old: StoredSend = serde_json::from_value(json).unwrap();

    assert!(old.files.is_empty());
}

#[test]
fn stored_names_lose_paths_and_control_characters() {
    assert_eq!(file("../../etc/pa\nss.txt").cleaned().name, "pass.txt");
    assert_eq!(file("C:\\x\\photo.png").cleaned().name, "photo.png");
}

#[test]
fn stored_names_are_capped_and_never_empty() {
    let long = file(&"x".repeat(400)).cleaned().name;

    assert_eq!(
        long.chars().count(),
        markhor_contract::attachment::MAX_NAME_CHARS
    );
    assert_eq!(file("/").cleaned().name, "attachment");
}
