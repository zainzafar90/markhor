use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::block::{Block, BlockKind};

use crate::share::select::selected_range;

/* total image bytes one export may carry */
pub const MAX_SHARE_IMAGE_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Pick {
    Found(AttachmentRef),
    OverBudget,
    Missing,
}

/* counted in the order the export lists names */
pub fn pick_image(
    blocks: &[Block],
    from_ordinal: Option<u64>,
    to_ordinal: Option<u64>,
    index: usize,
) -> Pick {
    let mut used = 0;
    let images = selected_range(blocks, from_ordinal, to_ordinal)
        .into_iter()
        .filter_map(|block| match &block.kind {
            BlockKind::UserText { attachments, .. } => Some(attachments),
            _ => None,
        })
        .flatten()
        .filter(|file| file.kind == AttachmentKind::Image);

    for (at, image) in images.enumerate() {
        let fits = used + image.size <= MAX_SHARE_IMAGE_BYTES;

        if at == index {
            return match fits {
                true => Pick::Found(image.clone()),
                false => Pick::OverBudget,
            };
        }

        if fits {
            used += image.size;
        }
    }

    Pick::Missing
}

#[cfg(test)]
#[path = "share-images-tests.rs"]
mod tests;
