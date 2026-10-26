use serde::{Deserialize, Serialize};

use crate::folder_files::RootId;
use crate::ids::EnvironmentId;

/* a larger image is refused, never cut */
pub const IMAGE_READ_CAP_BYTES: u64 = 8 * 1024 * 1024;

/* sniffed from the bytes, never from the file name */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageType {
    Png,
    Jpeg,
    Gif,
    Webp,
    Avif,
    /* shown as an image only, never inline */
    Svg,
}

/* same path rules as the text read; data is the whole file in base64 */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileImage {
    pub environment_id: EnvironmentId,
    pub root_id: RootId,
    pub path: String,
    pub size: u64,
    pub media_type: ImageType,
    pub data: String,
}
