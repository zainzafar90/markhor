use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* whole-file replies stop here */
pub const FULL_CAP_BYTES: u64 = 32 * 1024 * 1024;
/* one ranged reply stops here */
pub const RANGE_CAP_BYTES: u64 = 8 * 1024 * 1024;

const TYPES: [(&str, &str); 20] = [
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("aac", "audio/aac"),
    ("wav", "audio/wav"),
    ("flac", "audio/flac"),
    ("ogg", "audio/ogg"),
    ("oga", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("mp4", "video/mp4"),
    ("m4v", "video/mp4"),
    ("webm", "video/webm"),
    ("mov", "video/quicktime"),
    ("ttf", "font/ttf"),
    ("otf", "font/otf"),
    ("woff", "font/woff"),
    ("woff2", "font/woff2"),
    ("pdf", "application/pdf"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
];

/* extension decides; bytes are never sniffed */
pub fn media_type(path: &str) -> Result<&'static str, OpError> {
    let extension = path.rsplit_once('.').map(|(_, extension)| extension);

    TYPES
        .iter()
        .find(|(known, _)| extension.is_some_and(|text| text.eq_ignore_ascii_case(known)))
        .map(|(_, media)| *media)
        .ok_or_else(|| {
            OpError::rejected(
                ErrorCode::Unsupported,
                "that file is not media, a font, a PDF or an Office file",
            )
        })
}

#[derive(Debug, PartialEq, Eq)]
pub enum Window {
    Whole,
    /* inclusive, already capped */
    Part { start: u64, end: u64 },
    Unsatisfiable,
}

/* one range only; else whole file */
pub fn window(header: Option<&str>, size: u64) -> Window {
    let Some(spec) = header.and_then(|text| text.strip_prefix("bytes=")) else {
        return Window::Whole;
    };
    let Some((from, to)) = spec.split_once('-').filter(|_| !spec.contains(',')) else {
        return Window::Whole;
    };
    let (start, last) = match (from.trim().parse::<u64>(), to.trim().parse::<u64>()) {
        (Ok(start), Ok(end)) => (start, end),
        (Ok(start), Err(_)) if to.trim().is_empty() => (start, u64::MAX),
        (Err(_), Ok(tail)) if from.trim().is_empty() && tail > 0 => {
            (size.saturating_sub(tail), u64::MAX)
        }
        _ => return Window::Whole,
    };

    if start >= size || start > last {
        return Window::Unsatisfiable;
    }

    let end = last
        .min(size - 1)
        .min(start.saturating_add(RANGE_CAP_BYTES) - 1);

    Window::Part { start, end }
}

#[cfg(test)]
#[path = "folder-file-media-tests.rs"]
mod tests;
