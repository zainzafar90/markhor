use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* a link dies after this long unused */
pub const MEDIA_LINK_IDLE_SECS: u64 = 600;

/* one audio or video file, no bearer needed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaLink {
    pub environment_id: EnvironmentId,
    /* server-relative, like /v1/media-links/{id} */
    pub path: String,
    pub size: u64,
}
