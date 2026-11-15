use crate::artifacts::artifacts_list::artifact_entries;
use crate::ffi::ffi_records_chat::{ChatRow, RowBody, SendState};
use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::ffi::ffi_records_step::StepImages;

fn row(key: &str, body: RowBody) -> ChatRow {
    ChatRow {
        key: key.to_owned(),
        revision: 1,
        body,
    }
}

fn user(text: &str) -> ChatRow {
    row(
        "u",
        RowBody::User {
            text: text.to_owned(),
            attachments: Vec::new(),
            state: SendState::Sent,
            command_id: None,
            sent_at: None,
            recovery: Vec::new(),
            agent: None,
        },
    )
}

fn card(key: &str, caption: Option<&str>, files: &[(&str, FileCardKind, u64)]) -> ChatRow {
    let files = files
        .iter()
        .map(|(path, kind, size)| FileCardFile {
            path: (*path).to_owned(),
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            size: *size,
            kind: *kind,
        })
        .collect();

    row(
        key,
        RowBody::FileCard {
            files,
            caption: caption.map(str::to_owned),
        },
    )
}

fn paths(rows: Vec<ChatRow>) -> Vec<String> {
    artifact_entries(rows)
        .into_iter()
        .map(|entry| entry.path)
        .collect()
}

#[test]
fn no_cards_means_no_artifacts() {
    let step = row(
        "t",
        RowBody::ToolGroup {
            title: "Read".to_owned(),
            tools: Vec::new(),
            running: false,
            images: StepImages::of(Vec::new()),
        },
    );

    assert!(artifact_entries(Vec::new()).is_empty());
    assert!(artifact_entries(vec![user("hi"), step]).is_empty());
}

#[test]
fn a_cards_files_keep_card_order_and_share_the_caption() {
    let rows = vec![card(
        "c",
        Some("The result"),
        &[
            ("a.png", FileCardKind::Image, 5),
            ("b.md", FileCardKind::File, 7),
        ],
    )];
    let found = artifact_entries(rows);

    assert_eq!(found.len(), 2);
    assert_eq!(found[0].path, "a.png");
    assert_eq!(found[1].kind, FileCardKind::File);
    assert_eq!(found[1].size, 7);
    assert_eq!(found[1].caption.as_deref(), Some("The result"));
}

#[test]
fn the_newest_card_comes_first() {
    let rows = vec![
        card("c1", None, &[("old.png", FileCardKind::Image, 1)]),
        card("c2", None, &[("new.png", FileCardKind::Image, 1)]),
    ];

    assert_eq!(paths(rows), ["new.png", "old.png"]);
}

#[test]
fn a_path_shown_twice_counts_once_at_its_latest_card() {
    let rows = vec![
        card("c1", Some("first"), &[("a.png", FileCardKind::Image, 1)]),
        card("c2", None, &[("b.png", FileCardKind::Image, 1)]),
        card("c3", Some("second"), &[("a.png", FileCardKind::Image, 9)]),
    ];
    let found = artifact_entries(rows);

    assert_eq!(found.len(), 2);
    assert_eq!(found[0].path, "a.png");
    assert_eq!(found[0].caption.as_deref(), Some("second"));
    assert_eq!(found[0].size, 9);
    assert_eq!(found[0].row_key, "c3");
}

#[test]
fn a_path_twice_in_one_card_counts_once() {
    let rows = vec![card(
        "c",
        None,
        &[
            ("a.png", FileCardKind::Image, 1),
            ("a.png", FileCardKind::Image, 1),
        ],
    )];

    assert_eq!(paths(rows), ["a.png"]);
}

#[test]
fn name_and_folder_split_at_the_last_slash() {
    let rows = vec![card(
        "c",
        None,
        &[
            ("public/img/hero.png", FileCardKind::Image, 1),
            ("notes.md", FileCardKind::File, 1),
        ],
    )];
    let found = artifact_entries(rows);

    assert_eq!(found[0].name, "hero.png");
    assert_eq!(found[0].folder, "public/img");
    assert_eq!(found[1].folder, "");
}

#[test]
fn the_turn_is_the_nearest_earlier_user_message() {
    let rows = vec![
        card("c0", None, &[("early.png", FileCardKind::Image, 1)]),
        user("\n  Make a chart\nof sales"),
        card("c1", None, &[("a.png", FileCardKind::Image, 1)]),
        user("Now the logo"),
        card("c2", None, &[("b.png", FileCardKind::Image, 1)]),
    ];
    let found = artifact_entries(rows);

    assert_eq!(found[0].from.as_deref(), Some("Now the logo"));
    assert_eq!(found[1].from.as_deref(), Some("Make a chart"));
    assert_eq!(found[2].from, None);
}

#[test]
fn a_long_first_line_is_cut_at_sixty_characters() {
    let long = "é".repeat(80);
    let rows = vec![
        user(&long),
        card("c", None, &[("a", FileCardKind::File, 1)]),
    ];
    let from = artifact_entries(rows)[0].from.clone().unwrap_or_default();

    assert_eq!(from.chars().count(), 60);
    assert!(from.ends_with('…'));
}

#[test]
fn pages_sort_first_and_carry_the_flag() {
    let rows = vec![
        card("c1", None, &[("out/demo.html", FileCardKind::File, 900)]),
        card("c2", None, &[("shot.png", FileCardKind::Image, 1)]),
        card("c3", None, &[("notes.md", FileCardKind::File, 2)]),
        card("c4", None, &[("old.htm", FileCardKind::File, 3)]),
    ];
    let found = artifact_entries(rows);
    let order: Vec<(&str, bool)> = found
        .iter()
        .map(|entry| (entry.path.as_str(), entry.page))
        .collect();

    assert_eq!(
        order,
        [
            ("old.htm", true),
            ("out/demo.html", true),
            ("notes.md", false),
            ("shot.png", false),
        ]
    );
}

#[test]
fn a_too_large_html_file_is_not_a_page() {
    let rows = vec![card(
        "c",
        None,
        &[("big.html", FileCardKind::File, 5 * 1024 * 1024 + 1)],
    )];

    assert!(!artifact_entries(rows)[0].page);
}
