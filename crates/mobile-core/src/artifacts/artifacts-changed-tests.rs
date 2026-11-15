use crate::artifacts::artifacts_changed::{CHANGED_CAP, ChangedFile, artifact_list};
use crate::artifacts::artifacts_changes_client::changed_file;
use crate::diff::diff_view::DiffFileState;
use crate::ffi::ffi_records_chat::{ChatRow, RowBody, SendState};
use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};
use markhor_contract::git::{DiffFile, DiffFileStatus, DiffPatch};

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

fn show(key: &str, path: &str) -> ChatRow {
    let file = FileCardFile {
        path: path.to_owned(),
        name: path.rsplit('/').next().unwrap_or(path).to_owned(),
        size: 3,
        kind: FileCardKind::File,
    };

    row(
        key,
        RowBody::FileCard {
            files: vec![file],
            caption: None,
        },
    )
}

fn edit(key: &str, paths: &[&str]) -> ChatRow {
    let line = ToolLine {
        key: format!("{key}-line"),
        name: "Edit".to_owned(),
        summary: String::new(),
        status: ToolStatus::Done,
        has_output: true,
        images: StepImages::default(),
        edits: paths.iter().map(|path| (*path).to_owned()).collect(),
    };

    row(
        key,
        RowBody::ToolGroup {
            title: "Edited".to_owned(),
            tools: vec![line],
            running: false,
            images: StepImages::default(),
        },
    )
}

fn change(path: &str) -> ChangedFile {
    ChangedFile {
        path: path.to_owned(),
        state: DiffFileState::Modified,
        additions: Some(2),
        deletions: Some(1),
    }
}

fn changed_paths(rows: Vec<ChatRow>, changes: Vec<ChangedFile>) -> Vec<String> {
    artifact_list(rows, changes)
        .changed
        .into_iter()
        .map(|entry| entry.path)
        .collect()
}

#[test]
fn no_changes_leaves_the_shown_list_alone() {
    let list = artifact_list(vec![show("c", "a.md")], Vec::new());

    assert!(list.changed.is_empty());
    assert_eq!((list.count, list.more), (1, 0));
}

#[test]
fn created_and_edited_files_carry_their_counts() {
    let created = ChangedFile {
        state: DiffFileState::Added,
        additions: Some(84),
        deletions: Some(0),
        ..change("new.ts")
    };
    let list = artifact_list(Vec::new(), vec![created, change("old.ts")]);
    let found: Vec<_> = list
        .changed
        .iter()
        .map(|entry| {
            (
                entry.name.as_str(),
                entry.created,
                entry.additions,
                entry.deletions,
            )
        })
        .collect();

    assert_eq!(
        found,
        [
            ("new.ts", true, Some(84), Some(0)),
            ("old.ts", false, Some(2), Some(1)),
        ]
    );
}

#[test]
fn a_deleted_file_is_not_listed() {
    let gone = ChangedFile {
        state: DiffFileState::Deleted,
        ..change("gone.ts")
    };
    let list = artifact_list(Vec::new(), vec![gone, change("a.ts")]);

    assert_eq!(list.count, 1);
    assert_eq!(list.changed[0].path, "a.ts");
}

#[test]
fn a_renamed_file_lists_once_under_its_new_path_as_edited() {
    let moved = ChangedFile {
        state: DiffFileState::Renamed,
        ..change("src/new.ts")
    };
    let list = artifact_list(Vec::new(), vec![moved]);

    assert!(!list.changed[0].created);
    assert_eq!(list.changed[0].folder, "src");
}

#[test]
fn a_file_in_both_groups_appears_once_under_shown_marked_edited() {
    let list = artifact_list(
        vec![show("c", "a.md")],
        vec![change("a.md"), change("b.ts")],
    );

    assert_eq!(list.shown.len(), 1);
    assert!(list.shown[0].edited);
    assert_eq!(list.changed.len(), 1);
    assert_eq!(list.changed[0].path, "b.ts");
    assert_eq!(list.count, 2);
}

#[test]
fn a_shown_file_with_no_change_is_not_marked_edited() {
    let list = artifact_list(vec![show("c", "a.md")], vec![change("b.ts")]);

    assert!(!list.shown[0].edited);
}

#[test]
fn touched_files_come_newest_first_then_the_rest_in_diff_order() {
    let rows = vec![
        user("fix it"),
        edit("e1", &["/work/b.ts"]),
        edit("e2", &["/work/a.ts"]),
        edit("e3", &["/work/b.ts"]),
    ];

    assert_eq!(
        changed_paths(rows, vec![change("a.ts"), change("c.ts"), change("b.ts")]),
        ["b.ts", "a.ts", "c.ts"]
    );
}

#[test]
fn an_edit_step_ties_the_row_to_its_turn_and_row() {
    let rows = vec![
        user("Tidy the module\nplease"),
        edit("e1", &["/work/src/a.ts"]),
    ];
    let list = artifact_list(rows, vec![change("src/a.ts")]);

    assert_eq!(list.changed[0].row_key.as_deref(), Some("e1"));
    assert_eq!(list.changed[0].from.as_deref(), Some("Tidy the module"));
}

#[test]
fn a_changed_file_with_no_edit_step_has_no_turn() {
    let list = artifact_list(vec![user("hi")], vec![change("a.ts")]);

    assert_eq!(list.changed[0].row_key, None);
    assert_eq!(list.changed[0].from, None);
}

#[test]
fn an_edit_outside_the_folder_lists_nothing() {
    assert!(changed_paths(vec![edit("e", &["/tmp/other.txt"])], Vec::new()).is_empty());
    assert_eq!(
        changed_paths(vec![edit("e", &["/tmp/other.txt"])], vec![change("a.ts")]),
        ["a.ts"]
    );
}

#[test]
fn past_the_cap_the_rest_are_counted_not_listed() {
    let many: Vec<ChangedFile> = (0..CHANGED_CAP + 5)
        .map(|index| change(&format!("f{index}.ts")))
        .collect();
    let list = artifact_list(vec![show("c", "s.md")], many);

    assert_eq!(list.changed.len(), CHANGED_CAP);
    assert_eq!(list.more, 5);
    assert_eq!(list.count as usize, CHANGED_CAP + 1);
}

#[test]
fn a_changed_page_is_listed_as_a_file_never_shown() {
    let list = artifact_list(Vec::new(), vec![change("site/index.html")]);

    assert!(list.shown.is_empty());
    assert_eq!(list.changed[0].name, "index.html");
}

fn diff_file(patch: DiffPatch) -> DiffFile {
    DiffFile {
        path: "x.bin".to_owned(),
        old_path: None,
        status: DiffFileStatus::Added,
        additions: Some(9),
        deletions: Some(0),
        patch,
    }
}

#[test]
fn binary_and_oversized_files_lose_their_counts() {
    assert_eq!(changed_file(diff_file(DiffPatch::Binary)).additions, None);
    assert_eq!(
        changed_file(diff_file(DiffPatch::TooLarge { bytes: 5 })).deletions,
        None
    );

    let text = DiffPatch::Text {
        text: "+a".to_owned(),
    };

    assert_eq!(changed_file(diff_file(text)).additions, Some(9));
}
