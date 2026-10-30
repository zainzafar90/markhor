use std::path::PathBuf;

use markhor_contract::turn_input::TurnImage;

use super::{TurnFiles, with_files};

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
