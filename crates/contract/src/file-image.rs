use serde::{Deserialize, Serialize};

use crate::folder_files::RootId;
use crate::ids::EnvironmentId;

/* over the cap is refused, never cut */
pub const IMAGE_READ_CAP_BYTES: u64 = 8 * 1024 * 1024;

/* sniffed from bytes, never the name */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageType {
    Png,
    Jpeg,
    Gif,
    Webp,
    Avif,
    Ico,
    /* shown only as an image */
    Svg,
}

/* same path rules as the text read */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileImage {
    pub environment_id: EnvironmentId,
    pub root_id: RootId,
    pub path: String,
    pub size: u64,
    pub media_type: ImageType,
    pub data: String,
}
