use std::collections::BTreeMap;

use super::*;

const CDNS: [&str; 5] = [
    "https://cdnjs.cloudflare.com",
    "https://cdn.jsdelivr.net",
    "https://unpkg.com",
    "https://cdn.tailwindcss.com",
    "https://code.jquery.com",
];
const FORBIDDEN: [&str; 6] = [
    "allow-same-origin",
    "allow-top-navigation",
    "allow-popups",
    "'unsafe-eval'",
    "allow-top-navigation-by-user-activation",
    "allow-popups-to-escape-sandbox",
];

fn directives(policy: &str) -> BTreeMap<String, Vec<String>> {
    let mut parsed = BTreeMap::new();

    for part in policy.split(';') {
        let mut words = part.split_whitespace().map(str::to_owned);
        let name = words.next().unwrap();
        let previous = parsed.insert(name.clone(), words.collect::<Vec<_>>());

        assert!(previous.is_none(), "{name} appears twice");
    }

    parsed
}

fn with(first: &[&str], extra: &[&str]) -> Vec<String> {
    first
        .iter()
        .chain(CDNS.iter())
        .chain(extra.iter())
        .map(|word| word.to_string())
        .collect()
}

fn none() -> Vec<String> {
    vec!["'none'".to_owned()]
}

fn shared(policy: &BTreeMap<String, Vec<String>>) {
    assert_eq!(policy["default-src"], none());
    assert_eq!(
        policy["style-src"],
        with(&["'unsafe-inline'"], &["https://fonts.googleapis.com"])
    );
    assert_eq!(
        policy["font-src"],
        with(&[], &["https://fonts.gstatic.com"])
    );
    assert_eq!(policy["img-src"], with(&["data:", "blob:"], &[]));
    assert_eq!(policy["connect-src"], none());
    assert_eq!(policy["form-action"], none());
    assert_eq!(policy["base-uri"], none());
    assert_eq!(policy["webrtc"], ["'block'".to_owned()]);
    assert!(!policy.contains_key("frame-ancestors"));
}

fn no_forbidden_token(policy: &str) {
    let words: Vec<&str> = policy.split([';', ' ']).collect();

    for token in FORBIDDEN {
        assert!(!words.contains(&token), "{token} in {policy}");
    }
}

#[test]
fn the_play_policy_is_exactly_the_spec_sandbox() {
    let policy = directives(PLAY_POLICY);
    let sandbox = [
        "allow-scripts",
        "allow-forms",
        "allow-pointer-lock",
        "allow-modals",
    ];

    assert_eq!(policy.len(), 10);
    assert_eq!(policy["sandbox"], sandbox.map(str::to_owned).to_vec());
    assert_eq!(policy["script-src"], with(&["'unsafe-inline'"], &[]));
    shared(&policy);
    no_forbidden_token(PLAY_POLICY);
}

#[test]
fn the_still_policy_runs_nothing() {
    let policy = directives(STILL_POLICY);

    assert_eq!(policy.len(), 10);
    assert!(policy["sandbox"].is_empty());
    assert_eq!(policy["script-src"], none());
    shared(&policy);
    no_forbidden_token(STILL_POLICY);
}

#[test]
fn framing_is_self_plus_the_configured_origins_only() {
    let origins = [
        HeaderValue::from_static("http://localhost:5173"),
        HeaderValue::from_static("https://mac.tail1234.ts.net"),
        HeaderValue::from_static("https://evil; script-src *"),
    ];

    for mode in [PageMode::Play, PageMode::Still] {
        let value = crate::pages::wrapper::wrapper_policy(mode, &origins);
        let text = value.to_str().unwrap();
        let policy = directives(text);

        assert_eq!(policy.len(), 8);
        assert_eq!(policy["frame-src"], ["'self'".to_owned()]);
        assert_eq!(
            policy["frame-ancestors"],
            [
                "'self'",
                "http://localhost:5173",
                "https://mac.tail1234.ts.net"
            ]
            .map(str::to_owned)
            .to_vec()
        );
        no_forbidden_token(text);
    }

    assert_eq!(frame_ancestors(&[]), "frame-ancestors 'self'");
}

#[test]
fn the_permissions_policy_denies_every_listed_feature() {
    let features: BTreeMap<&str, &str> = PERMISSIONS_POLICY
        .split(", ")
        .map(|pair| pair.split_once('=').unwrap())
        .collect();

    for feature in [
        "camera",
        "microphone",
        "geolocation",
        "usb",
        "payment",
        "clipboard-read",
    ] {
        assert_eq!(features.get(feature), Some(&"()"), "{feature}");
    }

    assert!(features.values().all(|allow| *allow == "()"));
}

#[test]
fn a_page_response_carries_every_guard_header() {
    let mut headers = HeaderMap::new();

    page_headers(
        &mut headers,
        HeaderValue::from_static(content_policy(PageMode::Play)),
        CONTENT_ALLOWLIST,
    );

    for (name, value) in [
        ("content-type", "text/html; charset=utf-8"),
        ("x-content-type-options", "nosniff"),
        ("cache-control", "no-store"),
        ("referrer-policy", "no-referrer"),
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-site"),
        ("x-dns-prefetch-control", "off"),
        ("connection-allowlist", CONTENT_ALLOWLIST),
    ] {
        assert_eq!(headers[name], value, "{name}");
    }

    assert!(headers.contains_key("permissions-policy"));
    assert!(headers.contains_key("content-security-policy"));
    assert_eq!(headers.len(), 10);
}

#[test]
fn the_content_allowlist_names_exactly_the_policy_hosts() {
    let (list, rest) = CONTENT_ALLOWLIST.split_once(')').unwrap();
    let hosts: Vec<&str> = list
        .trim_start_matches('(')
        .split_whitespace()
        .map(|host| host.trim_matches('"').trim_end_matches("/*"))
        .collect();
    let mut expected = CDNS.to_vec();

    expected.extend(["https://fonts.googleapis.com", "https://fonts.gstatic.com"]);
    assert_eq!(hosts, expected);
    assert_eq!(rest, "; redirects=allow");
    assert!(!CONTENT_ALLOWLIST.contains("webrtc"));
    assert_eq!(WRAPPER_ALLOWLIST, "(response-origin)");
}
