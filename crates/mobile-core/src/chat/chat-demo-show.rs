use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::block::{Block, ConversationStatus, ConversationSummary};
use serde_json::json;
use uuid::Uuid;

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_demo::{Rows, Seed, assistant, user};
use crate::ffi::ffi_records_chat::{RowBody, RunEndKind};
use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};
use crate::pages::pages_demo::{DEMO_PAGE_PATH, DEMO_PAGE_SIZE};
use crate::session::session_core::Session;

pub const SHOW_ID: &str = "show-demo";
pub const SHOW_TASKS_ID: &str = "show-demo-tasks";
pub const SHOW_TITLE: &str = "Shown files";

pub fn is_show(id: &str) -> bool {
    id == SHOW_ID || id == SHOW_TASKS_ID
}

const NEXT_STEP: &str = r#"{"recap":"The theme row ships and the tests pass.","question":"Open the pull request?","replies":["Open it","Not yet"]}"#;

fn file(path: &str, size: u64, kind: FileCardKind) -> FileCardFile {
    FileCardFile {
        path: path.to_owned(),
        name: path.rsplit('/').next().unwrap_or(path).to_owned(),
        size,
        kind,
    }
}

fn card(key: &str, files: Vec<FileCardFile>, caption: Option<&str>) -> (String, RowBody) {
    (
        key.to_owned(),
        RowBody::FileCard {
            files,
            caption: caption.map(str::to_owned),
        },
    )
}

fn edits() -> (String, RowBody) {
    let paths = [
        "/work/demo/src/theme.rs",
        "/work/demo/docs/theme-notes.md",
        "/work/demo/src/settings.rs",
    ];
    let tools = paths
        .iter()
        .map(|path| ToolLine {
            key: format!("edit-{path}"),
            name: "Edit".to_owned(),
            summary: (*path).to_owned(),
            status: ToolStatus::Done,
            has_output: false,
            images: StepImages::default(),
            edits: vec![(*path).to_owned()],
        })
        .collect();

    (
        "show-edits".to_owned(),
        RowBody::ToolGroup {
            title: "Edited 3 files".to_owned(),
            tools,
            running: false,
            images: StepImages::default(),
        },
    )
}

fn rows() -> Rows {
    vec![
        user(1, "Show me the new settings screen and the notes."),
        assistant(1, false),
        edits(),
        card(
            "show-image",
            vec![file("shots/settings.png", 98_304, FileCardKind::Image)],
            Some("Settings with the dark mode row."),
        ),
        card(
            "show-file",
            vec![file("docs/theme-notes.md", 2_048, FileCardKind::File)],
            None,
        ),
        card(
            "show-page",
            vec![file(DEMO_PAGE_PATH, DEMO_PAGE_SIZE, FileCardKind::File)],
            Some("A small page you can play."),
        ),
        card(
            "show-gone",
            vec![file("shots/old-gone.png", 51_200, FileCardKind::Image)],
            Some("This one was deleted."),
        ),
        (
            "show-next".to_owned(),
            RowBody::NextStep {
                text: "Open the pull request?".to_owned(),
            },
        ),
        (
            "end".to_owned(),
            RowBody::RunEnd {
                kind: RunEndKind::Completed,
                label: "Finished in 1m 02s".to_owned(),
            },
        ),
    ]
}

pub fn seed() -> Seed {
    Seed {
        rows: rows(),
        older: Vec::new(),
        context: 31,
    }
}

fn block(value: serde_json::Value) -> Option<Block> {
    serde_json::from_value(value).ok()
}

/* real blocks drive the closing box */
pub fn seed_blocks(index: &mut BlockIndex) {
    let run = Uuid::from_u128(0x5409);

    let blocks = [
        block(json!({
            "block_id": "show-next", "ordinal": 1, "command_id": null, "run_id": run,
            "kind": "tool", "tool_id": "show-next", "name": "mcp__markhor__next_step",
            "input_preview": "{}", "input_blob_id": null, "is_error": false,
            "output_preview": NEXT_STEP, "blob_id": null,
        })),
        block(json!({
            "block_id": "show-end", "ordinal": 2, "command_id": null, "run_id": run,
            "kind": "run_status", "status": "completed", "error": null,
        })),
    ];

    index.upsert_batch(blocks.into_iter().flatten().collect());
}

pub fn show_summary(session: &Session, tasks: bool) -> Option<ConversationSummary> {
    let mut summary = session.lock().chats.first().cloned()?;

    summary.title = SHOW_TITLE.to_owned();
    summary.status = ConversationStatus::Idle;
    summary.pending_ask = None;
    summary.last_run_outcome = None;
    summary.last_model_at = Some("2026-11-14T00:00:00Z".to_owned());
    summary.context_tokens = Some(120_000);
    summary.background_task_count = u32::from(tasks);
    summary.background_tasks = tasks
        .then(|| BackgroundTask {
            id: "demo-task-show".to_owned(),
            kind: BackgroundTaskKind::Command,
            description: "pnpm test --watch".to_owned(),
        })
        .into_iter()
        .collect();

    Some(summary)
}
