use markhor_contract::block::{ConversationStatus, ConversationSummary};

use crate::chat::chat_demo::{Rows, Seed, assistant, user};
use crate::chat::chat_upload_phase::UploadPhase;
use crate::ffi::ffi_records_chat::{AttachmentView, RowBody, RunEndKind};
use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::ffi::ffi_records_step::StepImages;
use crate::session::session_core::Session;

pub const GALLERY_ID: &str = "gallery-demo";
pub const GALLERY_TITLE: &str = "Image gallery";

fn picture(id: &str, name: &str) -> AttachmentView {
    AttachmentView {
        attachment_id: id.to_owned(),
        name: name.to_owned(),
        mime: "image/png".to_owned(),
        is_image: true,
        size: 4096,
        upload: UploadPhase::Ready,
    }
}

fn sent() -> (String, RowBody) {
    let (key, mut body) = user(1, "Here is the broken layout, can you match it?");

    if let RowBody::User { attachments, .. } = &mut body {
        *attachments = vec![picture("demo-gallery-sent-0", "broken-layout.png")];
    }

    (key, body)
}

fn step() -> (String, RowBody) {
    let shots: Vec<AttachmentView> = (1..=3)
        .map(|n| {
            picture(
                &format!("demo-gallery-step-{n}"),
                &format!("desktop-0{n}.png"),
            )
        })
        .collect();

    (
        "t-gallery".to_owned(),
        RowBody::ToolGroup {
            title: "Read 3 files".to_owned(),
            tools: Vec::new(),
            running: false,
            images: StepImages::of(shots),
        },
    )
}

fn file(path: &str, size: u64) -> FileCardFile {
    FileCardFile {
        path: path.to_owned(),
        name: path.rsplit('/').next().unwrap_or(path).to_owned(),
        size,
        kind: FileCardKind::Image,
    }
}

fn card(key: &str, files: Vec<FileCardFile>, caption: &str) -> (String, RowBody) {
    (
        key.to_owned(),
        RowBody::FileCard {
            files,
            caption: Some(caption.to_owned()),
        },
    )
}

fn rows() -> Rows {
    vec![
        sent(),
        assistant(1, false),
        step(),
        card(
            "gallery-pages",
            vec![
                file("shots/long-tall.png", 9_406),
                file("shots/badge-small.png", 701),
            ],
            "The full page, and the badge.",
        ),
        card(
            "gallery-settings",
            vec![file("shots/settings.png", 98_304)],
            "Settings with the dark mode row.",
        ),
        (
            "end".to_owned(),
            RowBody::RunEnd {
                kind: RunEndKind::Completed,
                label: "Finished in 48s".to_owned(),
            },
        ),
    ]
}

pub fn seed() -> Seed {
    Seed {
        rows: rows(),
        older: Vec::new(),
        context: 22,
    }
}

pub fn gallery_summary(session: &Session) -> Option<ConversationSummary> {
    let mut summary = session.lock().chats.first().cloned()?;

    summary.title = GALLERY_TITLE.to_owned();
    summary.status = ConversationStatus::Idle;
    summary.pending_ask = None;
    summary.last_run_outcome = None;
    summary.background_task_count = 0;
    summary.background_tasks = Vec::new();

    Some(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::ffi_records_chat::ChatRow;
    use crate::gallery::gallery_list::gallery_items;

    #[test]
    fn the_demo_holds_a_gallery_of_seven() {
        let rows: Vec<ChatRow> = rows()
            .into_iter()
            .map(|(key, body)| ChatRow {
                key,
                revision: 1,
                body,
            })
            .collect();
        let all = [
            "att:demo-gallery-sent-0",
            "att:demo-gallery-step-1",
            "att:demo-gallery-step-2",
            "att:demo-gallery-step-3",
            "path:shots/long-tall.png",
            "path:shots/badge-small.png",
            "path:shots/settings.png",
        ];

        let keys = all.map(str::to_owned).to_vec();

        assert_eq!(gallery_items(rows, keys).len(), 7);
    }
}
