use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* the code from a zenro pair link, used once */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairClaim {
    pub code: String,
}

/* token is shown once; the server keeps a hash */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedDevice {
    pub environment_id: EnvironmentId,
    pub device_id: String,
    pub token: String,
}
