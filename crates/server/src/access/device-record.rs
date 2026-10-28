use serde::{Deserialize, Serialize};

use zenro_contract::device::DeviceKind;

use crate::access::device_capability::{Capabilities, Capability};

/* the file keeps the legacy `terminal` key */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "DeviceWire", into = "DeviceWire")]
pub struct Device {
    pub device_id: String,
    pub name: String,
    pub created_at_unix: u64,
    pub(in crate::access) token_sha256: String,
    pub capabilities: Capabilities,
    /* may change devices and mint pairing links */
    pub owner: bool,
    pub last_seen_unix: Option<u64>,
    pub kind: Option<DeviceKind>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceWire {
    device_id: String,
    name: String,
    created_at_unix: u64,
    token_sha256: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    terminal: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hub: bool,
    /* absent: owner unless hub */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    owner: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_seen_unix: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<DeviceKind>,
}

impl From<DeviceWire> for Device {
    fn from(wire: DeviceWire) -> Self {
        let mut capabilities = Capabilities::default();

        capabilities.set(Capability::Terminal, wire.terminal);
        capabilities.set(Capability::Hub, wire.hub);

        Self {
            device_id: wire.device_id,
            name: wire.name,
            created_at_unix: wire.created_at_unix,
            token_sha256: wire.token_sha256,
            capabilities,
            owner: wire.owner.unwrap_or(!wire.hub),
            last_seen_unix: wire.last_seen_unix,
            kind: wire.kind,
        }
    }
}

impl From<Device> for DeviceWire {
    fn from(device: Device) -> Self {
        let hub = device.capabilities.has(Capability::Hub);

        Self {
            terminal: device.capabilities.has(Capability::Terminal),
            hub,
            owner: (device.owner == hub).then_some(device.owner),
            last_seen_unix: device.last_seen_unix,
            kind: device.kind,
            device_id: device.device_id,
            name: device.name,
            created_at_unix: device.created_at_unix,
            token_sha256: device.token_sha256,
        }
    }
}

#[cfg(test)]
#[path = "device-record-tests.rs"]
mod tests;
