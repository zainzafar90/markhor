use crate::ffi::ffi_records_chat::AttachmentView;

pub const SHOWN_IMAGES: usize = 3;

/* first three kept images; rest counted */
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct StepImages {
    pub shown: Vec<AttachmentView>,
    pub more: u32,
}

impl StepImages {
    pub fn of(all: Vec<AttachmentView>) -> Self {
        let more = all.len().saturating_sub(SHOWN_IMAGES) as u32;

        Self {
            shown: all.into_iter().take(SHOWN_IMAGES).collect(),
            more,
        }
    }

    /* first three overall; count the rest */
    pub fn merged<'a>(parts: impl Iterator<Item = &'a StepImages>) -> Self {
        let (mut shown, mut more) = (Vec::new(), 0u32);

        for part in parts {
            more += part.more;
            shown.extend(part.shown.iter().cloned());
        }

        let extra = shown.len().saturating_sub(SHOWN_IMAGES) as u32;

        shown.truncate(SHOWN_IMAGES);

        Self {
            shown,
            more: more + extra,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(n: usize) -> AttachmentView {
        AttachmentView {
            attachment_id: format!("a{n}"),
            name: format!("{n}.png"),
            mime: "image/png".to_owned(),
            is_image: true,
            size: 1,
            upload: crate::chat::chat_upload_phase::UploadPhase::Ready,
        }
    }

    fn images(count: usize) -> StepImages {
        StepImages::of((0..count).map(view).collect())
    }

    #[test]
    fn the_first_three_show_and_the_rest_are_counted() {
        assert_eq!(images(0), StepImages::default());
        assert_eq!(images(2).more, 0);
        assert_eq!(images(4).shown.len(), 3);
        assert_eq!(images(4).more, 1);
    }

    #[test]
    fn a_group_keeps_the_first_three_across_lines_and_counts_all() {
        let lines = [images(2), images(4), images(0)];
        let group = StepImages::merged(lines.iter());

        assert_eq!(group.shown.len(), 3);
        assert_eq!(group.shown[2].attachment_id, "a0");
        assert_eq!(group.more, 3);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ToolStatus {
    Running,
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ToolLine {
    pub key: String,
    pub name: String,
    pub summary: String,
    pub status: ToolStatus,
    pub has_output: bool,
    pub images: StepImages,
    /* paths an edit step changed */
    pub edits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ToolDetail {
    pub name: String,
    pub input: String,
    pub output: Option<String>,
    pub failed: bool,
    pub truncated: bool,
}
