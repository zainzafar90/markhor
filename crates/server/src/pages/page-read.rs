use std::io::Read;
use std::path::Path;

use markhor_contract::page_link::PAGE_MAX_BYTES;
use markhor_contract::reply::ErrorCode;

use crate::files::open::open_unlinked;
use crate::op_error::OpError;
use crate::pages::check::{has_page_name, page_text, page_title};

pub struct Page {
    pub bytes: Vec<u8>,
    pub title: Option<String>,
}

fn not_a_page() -> OpError {
    OpError::rejected(
        ErrorCode::Unsupported,
        "only an .html or .htm file that starts with HTML can play",
    )
}

fn too_large() -> OpError {
    OpError::rejected(ErrorCode::FileTooLarge, "the page is over the 5 MiB limit")
}

/* the same no-follow walk show_file uses */
pub fn read_page(folder: &Path, relative: &Path) -> Result<Page, OpError> {
    if !has_page_name(relative) {
        return Err(not_a_page());
    }

    let opened = open_unlinked(folder, relative)?;

    if opened.metadata.len() > PAGE_MAX_BYTES {
        return Err(too_large());
    }

    let mut bytes = Vec::new();

    /* the file may grow after the stat */
    opened
        .file
        .take(PAGE_MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| OpError::Persistence(format!("cannot read the page: {error}")))?;

    if bytes.len() as u64 > PAGE_MAX_BYTES {
        return Err(too_large());
    }

    let title = page_text(&bytes).map(page_title).ok_or_else(not_a_page)?;

    Ok(Page { bytes, title })
}
