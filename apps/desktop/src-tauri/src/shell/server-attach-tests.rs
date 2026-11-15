use std::str::FromStr;

use super::{server_capability, target_for};
use tauri::ipc::RuntimeCapability;
use tauri::utils::acl::RemoteUrlPattern;

#[test]
fn page_capabilities_reach_only_main_windows() {
    let tauri::utils::acl::capability::CapabilityFile::Capability(capability) =
        server_capability("x", "https://server.test").build()
    else {
        panic!("expected one remote capability");
    };
    let local = include_str!("../../capabilities/local-page.json");

    assert_eq!(capability.windows, ["main-*"]);
    assert!(local.contains(r#""windows": ["main-*"]"#));
}

#[test]
fn server_pages_get_no_switch_power() {
    let attach = include_str!("server-attach.rs");
    let bridge = crate::window::bridge_source::PAGE_BRIDGE;
    let build = include_str!("../../build.rs");

    for word in ["offer", "switch"] {
        assert!(!attach.contains(&format!(".permission(\"allow-shell-{word}")));
        assert!(!bridge.contains(&format!("shell_{word}")));
        assert!(!build.contains(&format!("\"shell_{word}")));
    }
}

#[test]
fn the_capability_reaches_only_the_shell_document() {
    let tauri::utils::acl::capability::CapabilityFile::Capability(capability) =
        server_capability("x", "https://server.test").build()
    else {
        panic!("expected one remote capability");
    };
    let urls = capability
        .remote
        .map(|remote| remote.urls)
        .unwrap_or_default();
    let scope = |text: &str| {
        let url = tauri::Url::parse(text).unwrap();

        urls.iter()
            .any(|pattern| RemoteUrlPattern::from_str(pattern).unwrap().test(&url))
    };

    assert_eq!(urls, ["https://server.test/{index.html}?"]);
    assert!(scope("https://server.test/?c=1#token=x"));
    assert!(scope("https://server.test/index.html"));

    for text in [
        "https://server.test/page/0123456789abcdef0123456789abcdef",
        "https://server.test/page/0123456789abcdef0123456789abcdef/content",
        "https://server.test/PAGE/x",
        "https://server.test/x/../page/x",
        "https://server.test/assets/a.js",
        "https://other.test/",
    ] {
        assert!(!scope(text), "{text}");
    }
}

#[test]
fn a_pair_link_loads_only_its_own_shell_root() {
    let page = "https://server.test/page/0123456789abcdef0123456789abcdef#pair=a";

    assert_eq!(
        target_for("https://server.test", Some(page), None).map(String::from),
        Ok("https://server.test/#pair=a".to_owned())
    );
    assert!(target_for("https://other.test", Some(page), None).is_err());
    assert_eq!(
        target_for("https://server.test", None, Some("c1")).map(String::from),
        Ok("https://server.test/?c=c1".to_owned())
    );
}
