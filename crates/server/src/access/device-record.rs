use serde::{Deserialize, Serialize};

use markhor_contract::device::DeviceKind;

use crate::access::device_capability::{Capabilities, Capability};

/* previous release's keys only; rest in device-meta.json */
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
}

impl From<DeviceWire> for Device {
    fn from(wire: DeviceWire) -> Self {
        let mut capabilities = Capabilities::default();

        capabilities.set(Capability::Terminal, wire.terminal);
        capabilities.set(Capability::Hub, wire.hub);
        /* devices.json cannot carry it; meta overrides */
        capabilities.set(Capability::Preview, true);

        Self {
            device_id: wire.device_id,
            name: wire.name,
            created_at_unix: wire.created_at_unix,
            token_sha256: wire.token_sha256,
            capabilities,
            owner: !wire.hub,
            last_seen_unix: None,
            kind: None,
        }
    }
}

impl From<Device> for DeviceWire {
    fn from(device: Device) -> Self {
        Self {
            terminal: device.capabilities.has(Capability::Terminal),
            hub: device.capabilities.has(Capability::Hub),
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
