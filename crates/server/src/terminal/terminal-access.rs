use std::path::Path;

use markhor_contract::terminal::TerminalPermission;

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;

/* a public bind refuses even the host; the host token has no device switch */
pub fn permission(local_only: bool, owner: &DeviceOwner) -> TerminalPermission {
    if !local_only {
        return TerminalPermission::PublicBind;
    }

    if owner.id.is_none() {
        return TerminalPermission::DeviceOff;
    }

    match owner.capabilities.has(Capability::Terminal) {
        true => TerminalPermission::Allowed,
        false => TerminalPermission::DeviceOff,
    }
}

/* read fresh: a revoke or switch-off must stop a write that waited */
pub fn device_may_type(data_dir: &Path, owner: &DeviceOwner) -> bool {
    let Some(id) = owner.id.as_deref() else {
        return false;
    };

    match list_devices(data_dir) {
        Ok(devices) => devices
            .iter()
            .any(|device| device.device_id == id && device.capabilities.has(Capability::Terminal)),
        Err(error) => {
            tracing::warn!(%error, "cannot recheck a device; its queued input is refused");

            false
        }
    }
}

/* the message a refused caller reads */
pub fn refusal(permission: TerminalPermission) -> &'static str {
    match permission {
        TerminalPermission::Allowed => "terminal is allowed",
        TerminalPermission::DeviceOff => "terminal is off for this device",
        TerminalPermission::PublicBind => "terminal is off while the server allows a public bind",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::device_capability::Capabilities;

    fn device(on: bool) -> DeviceOwner {
        let mut capabilities = Capabilities::default();

        capabilities.set(Capability::Terminal, on);

        DeviceOwner {
            id: Some("phone".to_owned()),
            capabilities,
            is_owner: false,
        }
    }

    fn host() -> DeviceOwner {
        DeviceOwner {
            id: None,
            capabilities: Capabilities::ALL,
            is_owner: true,
        }
    }

    #[test]
    fn a_device_may_type_only_while_it_exists_with_its_switch_on() {
        use crate::access::device_store::{mint_device, revoke_device, set_device_capability};

        let dir = tempfile::tempdir().unwrap();
        let minted = mint_device(dir.path(), "phone").unwrap();
        let owner = DeviceOwner {
            id: Some(minted.device_id.clone()),
            capabilities: Capabilities::ALL,
            is_owner: false,
        };
        let on = |enabled| {
            set_device_capability(dir.path(), &minted.device_id, Capability::Terminal, enabled)
                .unwrap();
        };

        assert!(!device_may_type(dir.path(), &owner));

        on(true);
        assert!(device_may_type(dir.path(), &owner));

        on(false);
        assert!(!device_may_type(dir.path(), &owner));

        on(true);
        revoke_device(dir.path(), &minted.device_id).unwrap();
        assert!(!device_may_type(dir.path(), &owner));
        assert!(!device_may_type(dir.path(), &host()));
    }

    #[test]
    fn a_public_bind_refuses_even_the_host() {
        assert_eq!(permission(false, &host()), TerminalPermission::PublicBind);
        assert_eq!(
            permission(false, &device(true)),
            TerminalPermission::PublicBind
        );
    }

    #[test]
    fn the_host_token_has_no_switch_so_it_is_refused() {
        assert_eq!(permission(true, &host()), TerminalPermission::DeviceOff);
    }

    #[test]
    fn a_device_is_allowed_only_with_its_own_switch_on() {
        assert_eq!(permission(true, &device(true)), TerminalPermission::Allowed);
        assert_eq!(
            permission(true, &device(false)),
            TerminalPermission::DeviceOff
        );
    }
}
