#[cfg(test)]
mod tests {
    const CONFIG: &str = include_str!("../../tauri.conf.json");
    const ENTITLEMENTS: &str = include_str!("../../Entitlements.plist");

    #[test]
    fn the_bundle_asks_for_the_microphone_entitlement() {
        let config: serde_json::Value = serde_json::from_str(CONFIG).unwrap_or_default();
        let file = config["bundle"]["macOS"]["entitlements"].as_str();

        assert_eq!(file, Some("Entitlements.plist"));
        assert!(ENTITLEMENTS.contains("<key>com.apple.security.device.audio-input</key>"));
        assert!(ENTITLEMENTS.contains("<true/>"));
    }

    #[test]
    fn the_mobile_shell_registers_the_old_scheme_too() {
        let config: serde_json::Value = serde_json::from_str(CONFIG).unwrap_or_default();
        let schemes = &config["plugins"]["deep-link"]["mobile"][0]["scheme"];

        assert_eq!(schemes, &serde_json::json!(["markhor", "zenro"]));
    }
}
