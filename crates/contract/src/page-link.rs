use serde::{Deserialize, Serialize};

/* a page link dies this long after mint or renew */
pub const PAGE_LINK_LIFE_SECS: u64 = 600;
pub const PAGE_MAX_BYTES: u64 = 5 * 1024 * 1024;

/* path as the show_file card gave it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageOpenRequest {
    pub path: String,
}

/* url is server-relative: /page/{link_id} */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageLink {
    pub link_id: String,
    pub url: String,
    pub title: String,
    pub size: u64,
    pub expires_in_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRenewReply {
    pub expires_in_secs: u64,
}
