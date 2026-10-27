use zenro_contract::terminal::TerminalPermission;

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;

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
        }
    }

    fn host() -> DeviceOwner {
        DeviceOwner {
            id: None,
            capabilities: Capabilities::ALL,
        }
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
