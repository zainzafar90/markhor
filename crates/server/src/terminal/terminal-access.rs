use zenro_contract::terminal::TerminalPermission;

use crate::access::device_capability::{Capabilities, Capability};

/* a public bind refuses even the host */
pub fn permission(local_only: bool, capabilities: Capabilities) -> TerminalPermission {
    if !local_only {
        return TerminalPermission::PublicBind;
    }

    match capabilities.has(Capability::Terminal) {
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

    fn with_terminal(on: bool) -> Capabilities {
        let mut set = Capabilities::default();

        set.set(Capability::Terminal, on);

        set
    }

    #[test]
    fn a_public_bind_refuses_even_the_host() {
        assert_eq!(
            permission(false, Capabilities::ALL),
            TerminalPermission::PublicBind
        );
        assert_eq!(
            permission(false, with_terminal(true)),
            TerminalPermission::PublicBind
        );
    }

    #[test]
    fn the_host_is_allowed() {
        assert_eq!(
            permission(true, Capabilities::ALL),
            TerminalPermission::Allowed
        );
    }

    #[test]
    fn a_device_is_allowed_only_with_its_own_switch_on() {
        assert_eq!(
            permission(true, with_terminal(true)),
            TerminalPermission::Allowed
        );
        assert_eq!(
            permission(true, with_terminal(false)),
            TerminalPermission::DeviceOff
        );
    }
}
