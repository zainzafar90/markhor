use axum::http::{HeaderMap, HeaderValue};

use super::*;

fn map(pairs: &[(&str, &str)]) -> HeaderMap {
    let mut headers = HeaderMap::new();

    for (name, text) in pairs {
        headers.append(
            axum::http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
            HeaderValue::from_str(text).unwrap(),
        );
    }

    headers
}

fn text(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .map(|value| value.to_str().unwrap().to_owned())
}

#[test]
fn an_absolute_redirect_to_the_dev_server_moves_to_the_slot() {
    let origin = "http://100.64.0.9:41233";

    for (from, to) in [
        ("http://localhost:5173/login?x=1", "/login?x=1"),
        ("http://127.0.0.1:5173", ""),
        ("http://[::1]:5173/#top", "/#top"),
    ] {
        assert_eq!(
            rewrite_location(from, 5173, origin),
            Some(format!("{origin}{to}")),
            "{from}"
        );
    }
}

#[test]
fn redirects_to_other_hosts_or_ports_are_left_alone() {
    let origin = "http://100.64.0.9:41233";

    for location in [
        "http://localhost:51730/x",
        "http://localhost:3000/x",
        "https://localhost:5173/x",
        "http://example.com/x",
        "/relative",
    ] {
        assert_eq!(rewrite_location(location, 5173, origin), None, "{location}");
    }
}

#[test]
fn only_the_ui_may_frame_the_page_and_the_dev_servers_own_rule_is_replaced() {
    let upstream = map(&[
        ("x-frame-options", "DENY"),
        (
            "content-security-policy",
            "default-src 'self'; frame-ancestors 'none'; img-src *",
        ),
        ("content-type", "text/html"),
    ]);

    let policy = frame_policy(Some("http://100.64.0.9:7420")).unwrap();

    let sent = response_headers(
        &upstream,
        &Returning {
            upstream_port: 5173,
            public_origin: "http://h:1",
            frame_policy: &policy,
            upgrade: false,
        },
    );

    let policies: Vec<&str> = sent
        .get_all("content-security-policy")
        .iter()
        .map(|value| value.to_str().unwrap())
        .collect();

    assert!(sent.get("x-frame-options").is_none());

    assert_eq!(
        policies,
        [
            "default-src 'self'; img-src *",
            "frame-ancestors http://100.64.0.9:7420"
        ]
    );

    assert_eq!(text(&sent, "content-type").as_deref(), Some("text/html"));
}

#[test]
fn every_page_is_denied_capture_whatever_the_dev_server_says() {
    let upstream = map(&[
        ("permissions-policy", "geolocation=(), microphone=*"),
        ("feature-policy", "geolocation 'none'"),
    ]);

    let policy = frame_policy(None).unwrap();

    let sent = response_headers(
        &upstream,
        &Returning {
            upstream_port: 5173,
            public_origin: "http://h:1",
            frame_policy: &policy,
            upgrade: false,
        },
    );

    let policies: Vec<&str> = sent
        .get_all("permissions-policy")
        .iter()
        .map(|value| value.to_str().unwrap())
        .collect();

    assert_eq!(
        policies,
        ["geolocation=(), camera=(), microphone=(), display-capture=()"]
    );

    assert_eq!(
        text(&sent, "feature-policy").as_deref(),
        Some("geolocation 'none'")
    );
}

#[test]
fn without_a_known_ui_origin_nothing_may_frame_the_page() {
    assert_eq!(
        frame_policy(None).unwrap().to_str().unwrap(),
        "frame-ancestors 'none'"
    );
}

#[test]
fn upstream_cookies_named_for_markhor_are_dropped_and_others_pass() {
    let upstream = map(&[
        ("set-cookie", "__markhor_pv_41233=forged; Path=/"),
        ("set-cookie", "session=abc; Path=/; HttpOnly"),
    ]);

    let policy = frame_policy(None).unwrap();

    let sent = response_headers(
        &upstream,
        &Returning {
            upstream_port: 5173,
            public_origin: "http://h:1",
            frame_policy: &policy,
            upgrade: false,
        },
    );

    let cookies: Vec<&str> = sent
        .get_all("set-cookie")
        .iter()
        .map(|value| value.to_str().unwrap())
        .collect();

    assert_eq!(cookies, ["session=abc; Path=/; HttpOnly"]);
}

#[test]
fn a_switching_protocols_reply_keeps_its_upgrade_headers() {
    let upstream = map(&[
        ("connection", "Upgrade"),
        ("upgrade", "websocket"),
        ("sec-websocket-accept", "x"),
    ]);

    let policy = frame_policy(None).unwrap();

    let sent = response_headers(
        &upstream,
        &Returning {
            upstream_port: 5173,
            public_origin: "http://h:1",
            frame_policy: &policy,
            upgrade: true,
        },
    );

    assert_eq!(text(&sent, "upgrade").as_deref(), Some("websocket"));
    assert_eq!(text(&sent, "sec-websocket-accept").as_deref(), Some("x"));
    assert!(sent.get("content-security-policy").is_none());
}
