use std::path::Path;

use zenro_contract::terminal::TerminalPermission;

use crate::access::device_store::device_terminal_enabled;

/* the host's own token is the host; a device needs its switch */
pub fn decide(
    public_bind: bool,
    device: Option<&str>,
    device_on: impl FnOnce(&str) -> Result<bool, String>,
) -> Result<TerminalPermission, String> {
    if public_bind {
        return Ok(TerminalPermission::PublicBind);
    }

    let Some(device) = device else {
        return Ok(TerminalPermission::Allowed);
    };

    Ok(match device_on(device)? {
        true => TerminalPermission::Allowed,
        false => TerminalPermission::DeviceOff,
    })
}

pub fn permission(
    data_dir: &Path,
    public_bind: bool,
    device: Option<&str>,
) -> Result<TerminalPermission, String> {
    decide(public_bind, device, |id| {
        device_terminal_enabled(data_dir, id)
    })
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

    fn never(_: &str) -> Result<bool, String> {
        Err("the device list must not be read".to_owned())
    }

    #[test]
    fn a_public_bind_refuses_even_the_host_and_reads_no_device() {
        assert_eq!(
            decide(true, None, never),
            Ok(TerminalPermission::PublicBind)
        );
        assert_eq!(
            decide(true, Some("phone"), never),
            Ok(TerminalPermission::PublicBind)
        );
    }

    #[test]
    fn the_host_token_is_allowed_without_a_device_record() {
        assert_eq!(decide(false, None, never), Ok(TerminalPermission::Allowed));
    }

    #[test]
    fn a_device_is_allowed_only_with_its_own_switch_on() {
        assert_eq!(
            decide(false, Some("phone"), |_| Ok(true)),
            Ok(TerminalPermission::Allowed)
        );
        assert_eq!(
            decide(false, Some("phone"), |_| Ok(false)),
            Ok(TerminalPermission::DeviceOff)
        );
    }

    #[test]
    fn an_unreadable_device_list_is_an_error_not_a_default() {
        assert!(decide(false, Some("phone"), |_| Err("disk".to_owned())).is_err());
    }
}
