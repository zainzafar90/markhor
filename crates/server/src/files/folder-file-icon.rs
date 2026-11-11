use std::path::Path;

use markhor_contract::project_icon::{ICON_FILE_MAX_BYTES, IconChoice};
use markhor_contract::reply::ErrorCode;

use crate::files::image::{ReadImage, read_image};
use crate::files::open::Pin;
use crate::files::read::relative_file;
use crate::op_error::OpError;

const CANDIDATES: [&str; 13] = [
    "favicon.svg",
    "favicon.png",
    "public/favicon.svg",
    "public/favicon.png",
    "static/favicon.svg",
    "static/favicon.png",
    "src/app/icon.svg",
    "app/icon.svg",
    "favicon.ico",
    "public/favicon.ico",
    "static/favicon.ico",
    "src/app/favicon.ico",
    "app/favicon.ico",
];

fn skippable(error: &OpError) -> bool {
    matches!(
        error.code(),
        ErrorCode::PathNotFound
            | ErrorCode::PathOutsideHome
            | ErrorCode::FileTooLarge
            | ErrorCode::Unsupported
            | ErrorCode::Invalid
    )
}

/* a file can grow after it was chosen */
fn read_icon(root: &Path, path: &str) -> Result<ReadImage, OpError> {
    let image = read_image(root, Pin::Trusted, &relative_file(path)?)?;

    if image.size > ICON_FILE_MAX_BYTES {
        return Err(OpError::rejected(
            ErrorCode::FileTooLarge,
            "the icon is over the 256 KiB limit",
        ));
    }

    Ok(image)
}

/* broken choice falls back to search */
pub fn chosen_or_found(
    root: &Path,
    chosen: Option<IconChoice>,
) -> Result<Option<(String, ReadImage)>, OpError> {
    if let Some(IconChoice::File { path }) = chosen {
        match read_icon(root, &path) {
            Ok(image) => return Ok(Some((path, image))),
            Err(error) if skippable(&error) => {}
            Err(error) => return Err(error),
        }
    }

    find_icon(root)
}

pub fn find_icon(root: &Path) -> Result<Option<(String, ReadImage)>, OpError> {
    for candidate in CANDIDATES {
        match read_icon(root, candidate) {
            Ok(image) => return Ok(Some((candidate.to_owned(), image))),
            Err(error) if skippable(&error) => {}
            Err(error) => return Err(error),
        }
    }

    Ok(None)
}

#[cfg(test)]
#[path = "folder-file-icon-tests.rs"]
mod tests;
