use std::collections::HashSet;

use crate::ffi::ffi_records_chat::{AttachmentView, ChatRow, RowBody};
use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::gallery::gallery_item::{
    GalleryItem, GalleryOpening, gallery_attachment_item, gallery_project_item,
};

fn attached(file: &AttachmentView) -> Option<GalleryItem> {
    file.is_image
        .then(|| gallery_attachment_item(&file.attachment_id, &file.name))
}

fn shown(file: &FileCardFile) -> Option<GalleryItem> {
    (file.kind == FileCardKind::Image).then(|| gallery_project_item(&file.path, &file.name))
}

fn row_items(body: &RowBody) -> Vec<GalleryItem> {
    match body {
        RowBody::User { attachments, .. } => attachments.iter().filter_map(attached).collect(),
        RowBody::ToolGroup { images, .. } => images.shown.iter().filter_map(attached).collect(),
        RowBody::FileCard { files, .. } => files.iter().filter_map(shown).collect(),
        _ => Vec::new(),
    }
}

/* transcript order; loaded keys only; same image once */
#[uniffi::export]
pub fn gallery_items(rows: Vec<ChatRow>, loaded: Vec<String>) -> Vec<GalleryItem> {
    let loaded: HashSet<String> = loaded.into_iter().collect();
    let mut seen = HashSet::new();

    rows.iter()
        .flat_map(|row| row_items(&row.body))
        .filter(|item| loaded.contains(&item.key) && seen.insert(item.key.clone()))
        .collect()
}

/* an image outside the list opens alone */
#[uniffi::export]
pub fn gallery_opening(items: Vec<GalleryItem>, open: GalleryItem) -> GalleryOpening {
    match items.iter().position(|item| item.key == open.key) {
        Some(start) => GalleryOpening {
            items,
            start: start as u32,
        },
        None => GalleryOpening {
            items: vec![open],
            start: 0,
        },
    }
}
