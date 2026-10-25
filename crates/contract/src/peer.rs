use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* rejected: the peer refused the hub's token */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeerStatus {
    Online,
    Offline,
    Rejected,
}

/* peer_environment_id is known only while online */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeerInfo {
    pub peer_id: String,
    pub status: PeerStatus,
    pub peer_environment_id: Option<EnvironmentId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeerList {
    pub environment_id: EnvironmentId,
    pub peers: Vec<PeerInfo>,
}
