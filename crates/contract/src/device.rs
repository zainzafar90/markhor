use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* the code is used once */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairClaim {
    pub code: String,
}

/* shown once; the server keeps a hash */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedDevice {
    pub environment_id: EnvironmentId,
    pub device_id: String,
    pub token: String,
}

/* a guess from the pairing browser */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Phone,
    Tablet,
    Computer,
    Hub,
}

fn preview_on() -> bool {
    true
}

/* never carries a token or its hash */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceInfo {
    pub device_id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<DeviceKind>,
    pub paired_at_unix: u64,
    /* absent: not seen since tracking began */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_unix: Option<u64>,
    pub terminal: bool,
    /* absent from older servers, which never gated it */
    #[serde(default = "preview_on")]
    pub preview: bool,
    pub hub: bool,
    pub owner: bool,
    /* the device that asked */
    pub current: bool,
}

/* can_manage: asker is an owner; others read */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceList {
    pub environment_id: EnvironmentId,
    pub can_manage: bool,
    pub devices: Vec<DeviceInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenameDevice {
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetDeviceSwitch {
    pub enabled: bool,
}

/* confirm_self: needed to revoke the asking device */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeDevice {
    #[serde(default)]
    pub confirm_self: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPairingLink {
    pub name: String,
}

/* the link is the page address plus #pair=code */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairingLink {
    pub environment_id: EnvironmentId,
    pub code: String,
    pub expires_at_unix: u64,
    pub ttl_secs: u64,
}
