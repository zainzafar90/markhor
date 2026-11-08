use markhor_contract::device::{DeviceInfo, DeviceKind, DeviceList};
use markhor_contract::ids::EnvironmentId;

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::device_record::Device;

fn kind_of(device: &Device) -> Option<DeviceKind> {
    match device.capabilities.has(Capability::Hub) {
        true => Some(DeviceKind::Hub),
        false => device.kind,
    }
}

/* copies named fields only, so no token leaks */
fn device_info(device: &Device, asker: &DeviceOwner) -> DeviceInfo {
    DeviceInfo {
        device_id: device.device_id.clone(),
        name: device.name.clone(),
        kind: kind_of(device),
        paired_at_unix: device.created_at_unix,
        last_seen_unix: device.last_seen_unix,
        terminal: device.capabilities.has(Capability::Terminal),
        preview: device.capabilities.has(Capability::Preview),
        hub: device.capabilities.has(Capability::Hub),
        owner: device.owner,
        current: asker.id.as_deref() == Some(device.device_id.as_str()),
    }
}

pub fn device_list(env: EnvironmentId, devices: &[Device], asker: &DeviceOwner) -> DeviceList {
    DeviceList {
        environment_id: env,
        can_manage: asker.is_owner,
        devices: devices
            .iter()
            .map(|device| device_info(device, asker))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::device_capability::Capabilities;
    use crate::access::device_hub::mint_hub_device;
    use crate::access::device_store::{list_devices, mint_device};
    use uuid::Uuid;

    fn asker(id: Option<&str>, is_owner: bool) -> DeviceOwner {
        DeviceOwner {
            id: id.map(str::to_owned),
            capabilities: Capabilities::default(),
            is_owner,
        }
    }

    #[test]
    fn a_reply_holds_no_token_and_no_token_hash() {
        let dir = tempfile::tempdir().unwrap();
        let minted = mint_device(dir.path(), "phone").unwrap();
        let devices = list_devices(dir.path()).unwrap();
        let hash = devices[0].token_sha256.clone();
        let reply = device_list(EnvironmentId(Uuid::nil()), &devices, &asker(None, true));
        let text = serde_json::to_string(&reply).unwrap();

        assert!(!text.contains(&minted.token));
        assert!(!text.contains(&hash));
        assert!(!text.contains("token"));
    }

    #[test]
    fn only_the_asking_device_is_current_and_a_hub_reads_as_a_hub() {
        let dir = tempfile::tempdir().unwrap();
        let phone = mint_device(dir.path(), "phone").unwrap();

        mint_hub_device(dir.path(), "vps").unwrap();

        let devices = list_devices(dir.path()).unwrap();
        let reply = device_list(
            EnvironmentId(Uuid::nil()),
            &devices,
            &asker(Some(&phone.device_id), false),
        );

        assert!(!reply.can_manage);
        assert_eq!(
            reply.devices.iter().map(|d| d.current).collect::<Vec<_>>(),
            vec![true, false]
        );
        assert_eq!(reply.devices[1].kind, Some(DeviceKind::Hub));
    }
}
