use markhor_contract::device::DeviceKind;

/* a guess; iPadOS in desktop mode reads as a computer */
pub fn kind_from_user_agent(agent: &str) -> Option<DeviceKind> {
    if agent.contains("iPad") {
        return Some(DeviceKind::Tablet);
    }

    if agent.contains("iPhone") || agent.contains("iPod") {
        return Some(DeviceKind::Phone);
    }

    if agent.contains("Android") {
        return match agent.contains("Mobile") {
            true => Some(DeviceKind::Phone),
            false => Some(DeviceKind::Tablet),
        };
    }

    let desktop = ["Macintosh", "Windows", "X11", "CrOS", "Linux"];

    desktop
        .iter()
        .any(|marker| agent.contains(marker))
        .then_some(DeviceKind::Computer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_browsers_map_to_a_kind_and_junk_maps_to_none() {
        let cases = [
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)",
                Some(DeviceKind::Phone),
            ),
            (
                "Mozilla/5.0 (iPad; CPU OS 18_0 like Mac OS X)",
                Some(DeviceKind::Tablet),
            ),
            (
                "Mozilla/5.0 (Linux; Android 15; Pixel 9) Mobile Safari",
                Some(DeviceKind::Phone),
            ),
            (
                "Mozilla/5.0 (Linux; Android 15; Tab S9) Safari",
                Some(DeviceKind::Tablet),
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)",
                Some(DeviceKind::Computer),
            ),
            ("curl/8.0", None),
            ("", None),
        ];

        for (agent, expected) in cases {
            assert_eq!(kind_from_user_agent(agent), expected, "{agent}");
        }
    }
}
