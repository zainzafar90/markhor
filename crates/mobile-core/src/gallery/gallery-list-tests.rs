use crate::chat::chat_upload_phase::UploadPhase;
use crate::ffi::ffi_records_chat::{AttachmentView, ChatRow, RowBody, SendState};
use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::ffi::ffi_records_step::StepImages;
use crate::gallery::gallery_item::{GalleryItem, gallery_attachment_item, gallery_project_item};
use crate::gallery::gallery_list::{gallery_items, gallery_opening};

fn view(id: &str, is_image: bool) -> AttachmentView {
    AttachmentView {
        attachment_id: id.to_owned(),
        name: format!("{id}.jpg"),
        mime: "image/jpeg".to_owned(),
        is_image,
        size: 10,
        upload: UploadPhase::Ready,
    }
}

fn row(key: &str, body: RowBody) -> ChatRow {
    ChatRow {
        key: key.to_owned(),
        revision: 1,
        body,
    }
}

fn user(attachments: Vec<AttachmentView>) -> ChatRow {
    row(
        "u",
        RowBody::User {
            text: "look".to_owned(),
            attachments,
            state: SendState::Sent,
            command_id: None,
            sent_at: None,
            recovery: Vec::new(),
            agent: None,
        },
    )
}

fn step(ids: &[&str]) -> ChatRow {
    row(
        "t",
        RowBody::ToolGroup {
            title: "Read".to_owned(),
            tools: Vec::new(),
            running: false,
            images: StepImages::of(ids.iter().map(|id| view(id, true)).collect()),
        },
    )
}

fn card(files: &[(&str, FileCardKind)]) -> ChatRow {
    let files = files
        .iter()
        .map(|(path, kind)| FileCardFile {
            path: (*path).to_owned(),
            name: (*path).to_owned(),
            size: 10,
            kind: *kind,
        })
        .collect();

    row(
        "f",
        RowBody::FileCard {
            files,
            caption: None,
        },
    )
}

fn keys(items: &[GalleryItem]) -> Vec<&str> {
    items.iter().map(|item| item.key.as_str()).collect()
}

fn loaded(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn sent_kept_and_shown_images_come_in_transcript_order() {
    let rows = vec![
        user(vec![view("a", true), view("note", false), view("b", true)]),
        step(&["c"]),
        card(&[
            ("public/hero.png", FileCardKind::Image),
            ("notes.md", FileCardKind::File),
        ]),
    ];
    let all = loaded(&[
        "att:a",
        "att:b",
        "att:c",
        "att:note",
        "path:public/hero.png",
        "path:notes.md",
    ]);

    assert_eq!(
        keys(&gallery_items(rows, all)),
        ["att:a", "att:b", "att:c", "path:public/hero.png"]
    );
}

#[test]
fn the_same_attachment_shown_twice_appears_once() {
    let rows = vec![
        user(vec![view("a", true)]),
        step(&["a"]),
        user(vec![view("a", true)]),
    ];

    assert_eq!(keys(&gallery_items(rows, loaded(&["att:a"]))), ["att:a"]);
}

#[test]
fn images_not_loaded_yet_are_skipped() {
    let rows = vec![
        user(vec![view("a", true), view("b", true)]),
        step(&["c"]),
        card(&[
            ("one.png", FileCardKind::Image),
            ("two.png", FileCardKind::Image),
        ]),
    ];

    assert_eq!(
        keys(&gallery_items(rows, loaded(&["att:b", "path:two.png"]))),
        ["att:b", "path:two.png"]
    );
}

#[test]
fn opening_finds_the_image_in_the_list() {
    let items = vec![
        gallery_project_item("a.png", "a"),
        gallery_project_item("b.png", "b"),
        gallery_project_item("c.png", "c"),
    ];
    let opening = gallery_opening(items, gallery_project_item("b.png", "b"));

    assert_eq!(opening.start, 1);
    assert_eq!(opening.items.len(), 3);
}

#[test]
fn an_image_outside_the_list_opens_alone() {
    let opening = gallery_opening(
        vec![gallery_project_item("a.png", "a")],
        gallery_attachment_item("x", "x.png"),
    );

    assert_eq!(opening.start, 0);
    assert_eq!(keys(&opening.items), ["att:x"]);
}
