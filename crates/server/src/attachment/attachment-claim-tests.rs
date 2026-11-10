use std::path::PathBuf;

use markhor_contract::turn_input::TurnImage;

use super::{FileDelivery, TurnFiles, file_note, with_files};

fn image() -> TurnImage {
    TurnImage {
        path: PathBuf::from("/data/attachments/1"),
        mime: "image/png".to_owned(),
        name: "shot.png".to_owned(),
    }
}

#[test]
fn an_image_only_message_gets_the_fixed_body_so_the_agent_never_sees_empty_text() {
    let files = TurnFiles {
        images: vec![image()],
        notes: Vec::new(),
        all_images: true,
    };

    assert_eq!(
        with_files(String::new(), &files),
        "See the attached image(s)."
    );
    assert_eq!(with_files("look".to_owned(), &files), "look");
}

#[test]
fn files_ride_as_saved_paths_after_the_text() {
    let files = TurnFiles {
        images: Vec::new(),
        notes: vec!["[Attached file \"a.txt\" is saved at: /data/attachments/2]".to_owned()],
        all_images: false,
    };

    assert_eq!(
        with_files(" ".to_owned(), &files),
        "See the attached file(s).\n\n[Attached file \"a.txt\" is saved at: /data/attachments/2]"
    );
}

#[test]
fn a_message_without_attachments_is_untouched() {
    assert_eq!(with_files("hi".to_owned(), &TurnFiles::default()), "hi");
}

fn stored(name: &str, mime: &str, bytes: &[u8]) -> (tempfile::TempDir, TurnImage) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("1");

    std::fs::write(&path, bytes).unwrap();

    let file = TurnImage {
        path,
        mime: mime.to_owned(),
        name: name.to_owned(),
    };

    (dir, file)
}

#[test]
fn inline_delivery_sends_text_and_spends_the_budget() {
    let (_dir, file) = stored("a.csv", "text/csv", b"x,y");
    let mut budget = 10;
    let note = file_note(&file, FileDelivery::InlineText, &mut budget);

    assert!(note.contains("--- begin a.csv ---\nx,y\n"));
    assert_eq!(budget, 7);
}

#[test]
fn by_path_delivery_and_documents_without_text_stay_a_path() {
    let (_dir, csv) = stored("a.csv", "text/csv", b"x,y");
    let (_pdf, pdf) = stored("a.pdf", "application/pdf", b"%PDF");
    let mut budget = 100;

    for (file, delivery) in [
        (&csv, FileDelivery::ByPath),
        (&pdf, FileDelivery::InlineText),
    ] {
        let note = file_note(file, delivery, &mut budget);

        assert!(note.contains("is saved at:") && !note.contains("not inlined"));
    }

    assert_eq!(budget, 100);
}

#[test]
fn text_over_the_message_budget_says_why_and_keeps_the_path() {
    let (_dir, file) = stored("big.txt", "text/plain", &[b'a'; 20]);
    let mut budget = 10;
    let note = file_note(&file, FileDelivery::InlineText, &mut budget);

    assert!(note.contains("is saved at:") && note.contains("text not inlined: larger than"));
    assert_eq!(budget, 10);
}
