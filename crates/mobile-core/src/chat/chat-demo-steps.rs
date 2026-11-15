use crate::chat::chat_upload_phase::UploadPhase;
use crate::ffi::ffi_records_chat::{AttachmentView, RowBody};
use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};

fn line(key: &str, name: &str, summary: &str) -> ToolLine {
    ToolLine {
        key: key.to_owned(),
        name: name.to_owned(),
        summary: summary.to_owned(),
        status: ToolStatus::Done,
        has_output: false,
        images: StepImages::default(),
        edits: Vec::new(),
    }
}

fn picture(n: usize) -> AttachmentView {
    AttachmentView {
        attachment_id: format!("demo-step-image-{n}"),
        name: format!("desktop-0{n}.png"),
        mime: "image/png".to_owned(),
        is_image: true,
        size: 1024,
        upload: UploadPhase::Ready,
    }
}

/* a run the agent started on its own */
pub fn parked(n: usize) -> (String, RowBody) {
    (
        format!("grp:wake:{n}"),
        RowBody::ToolGroup {
            title: "Ran 2 commands, read 2 files, used a tool".to_owned(),
            tools: vec![
                line("demo-tool-p1", "Bash", "cat /tmp/tasks/build.output"),
                line("demo-tool-p2", "Read", "/tmp/showcase/desktop-00.png"),
                line("demo-tool-p3", "Read", "/tmp/showcase/desktop-01.png"),
                line("demo-tool-p4", "Bash", "npx tsx /tmp/gate-try/run.mts"),
                line("demo-tool-p5", "Task", ""),
            ],
            running: false,
            images: StepImages::default(),
        },
    )
}

/* reads with pictures: three show, two counted */
pub fn looked(n: usize) -> (String, RowBody) {
    let mut first = line("demo-tool-i1", "Read", "/tmp/showcase/desktop-00.png");
    let mut second = line("demo-tool-i2", "Read", "/tmp/showcase/desktop-01.png");

    first.images = StepImages::of((0..2).map(picture).collect());
    second.images = StepImages::of((2..5).map(picture).collect());

    let images = StepImages::merged([&first.images, &second.images].into_iter());

    (
        format!("t-looked{n}"),
        RowBody::ToolGroup {
            title: "Read 2 files".to_owned(),
            tools: vec![first, second],
            running: false,
            images,
        },
    )
}

/* thinking between commands folds into the count */
pub fn thinking(n: usize) -> (String, RowBody) {
    (
        format!("t-think{n}"),
        RowBody::ToolGroup {
            title: "Ran 3 commands".to_owned(),
            tools: vec![
                line("demo-tool-k1", "Bash", "pnpm typecheck"),
                line("demo-tool-k2", "Thinking", "The audit graded 24 live parts"),
                line("demo-tool-k3", "Bash", "cat > audit.md"),
                line("demo-tool-k4", "Thinking", "Next the failing fixture"),
                line("demo-tool-k5", "Bash", "pnpm test"),
            ],
            running: false,
            images: StepImages::default(),
        },
    )
}

pub fn calm(n: usize) -> (String, RowBody) {
    (
        format!("t-calm{n}"),
        RowBody::ToolGroup {
            title: "Ran 2 commands, read 3 files".to_owned(),
            tools: vec![
                line("demo-tool-c1", "Bash", "git status"),
                line("demo-tool-c2", "Read", "settings.rs"),
            ],
            running: false,
            images: StepImages::default(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_looked_row_shows_three_and_counts_two() {
        let (_, RowBody::ToolGroup { images, tools, .. }) = looked(1) else {
            unreachable!("looked is a group");
        };

        assert_eq!(images.shown.len(), 3);
        assert_eq!(images.more, 2);
        assert_eq!(tools[1].images.shown.len(), 3);
    }
}
