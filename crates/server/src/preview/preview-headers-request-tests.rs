use axum::http::{HeaderMap, HeaderValue, header};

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

fn outgoing(websocket: bool) -> Outgoing<'static> {
    Outgoing {
        public_host: "100.64.0.9:41233",
        upstream_port: 5173,
        websocket,
    }
}

fn text(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .map(|value| value.to_str().unwrap().to_owned())
}

#[test]
fn the_dev_server_sees_localhost_and_the_public_host_in_forwarded_headers() {
    let incoming = map(&[("host", "100.64.0.9:41233"), ("accept", "text/html")]);
    let sent = request_headers(&incoming, &outgoing(false)).unwrap();

    assert_eq!(text(&sent, "host").as_deref(), Some("localhost:5173"));
    assert_eq!(
        text(&sent, "x-forwarded-host").as_deref(),
        Some("100.64.0.9:41233")
    );
    assert_eq!(text(&sent, "x-forwarded-proto").as_deref(), Some("http"));
    assert_eq!(text(&sent, "accept").as_deref(), Some("text/html"));
}

#[test]
fn markhor_cookies_and_spoofed_forwarding_headers_never_reach_the_dev_server() {
    let incoming = map(&[
        ("host", "x:1"),
        (
            "cookie",
            "theme=dark; __zenro_pv_41233=tok; __markhor_pv_41233=t",
        ),
        ("x-forwarded-for", "6.6.6.6"),
        ("x-forwarded-host", "evil.example"),
        ("forwarded", "for=6.6.6.6"),
        ("proxy-authorization", "Basic abc"),
    ]);
    let sent = request_headers(&incoming, &outgoing(false)).unwrap();

    assert_eq!(text(&sent, "cookie").as_deref(), Some("theme=dark"));
    assert!(sent.get("x-forwarded-for").is_none());
    assert!(sent.get("forwarded").is_none());
    assert!(sent.get("proxy-authorization").is_none());
    assert_eq!(
        text(&sent, "x-forwarded-host").as_deref(),
        Some("100.64.0.9:41233")
    );
}

#[test]
fn a_request_with_only_markhor_cookies_sends_no_cookie_header() {
    let incoming = map(&[("cookie", "__zenro_pv_41233=tok")]);
    let sent = request_headers(&incoming, &outgoing(false)).unwrap();

    assert!(sent.get(header::COOKIE).is_none());
}

#[test]
fn hop_headers_and_the_headers_they_name_are_dropped() {
    let incoming = map(&[
        ("connection", "keep-alive, x-secret"),
        ("x-secret", "1"),
        ("keep-alive", "timeout=5"),
        ("te", "trailers"),
    ]);
    let sent = request_headers(&incoming, &outgoing(false)).unwrap();

    for name in ["connection", "x-secret", "keep-alive", "te", "upgrade"] {
        assert!(sent.get(name).is_none(), "{name}");
    }
}

#[test]
fn a_websocket_upgrade_keeps_its_handshake_and_presents_a_local_origin() {
    let incoming = map(&[
        ("connection", "Upgrade"),
        ("upgrade", "websocket"),
        ("origin", "http://100.64.0.9:41233"),
        ("sec-websocket-key", "k"),
        ("sec-websocket-protocol", "vite-hmr"),
    ]);

    assert!(is_websocket(&incoming));

    let sent = request_headers(&incoming, &outgoing(true)).unwrap();

    assert_eq!(text(&sent, "upgrade").as_deref(), Some("websocket"));
    assert_eq!(text(&sent, "connection").as_deref(), Some("upgrade"));
    assert_eq!(
        text(&sent, "origin").as_deref(),
        Some("http://localhost:5173")
    );
    assert_eq!(text(&sent, "sec-websocket-key").as_deref(), Some("k"));
    assert_eq!(
        text(&sent, "sec-websocket-protocol").as_deref(),
        Some("vite-hmr")
    );
}

#[test]
fn an_ordinary_request_keeps_the_browsers_origin() {
    let incoming = map(&[("origin", "http://100.64.0.9:41233")]);
    let sent = request_headers(&incoming, &outgoing(false)).unwrap();

    assert_eq!(
        text(&sent, "origin").as_deref(),
        Some("http://100.64.0.9:41233")
    );
}

#[test]
fn a_websocket_origin_must_be_the_slots_own() {
    let own = "100.64.0.9:41233";
    let from = |origin: &str| websocket_origin_ok(&map(&[("origin", origin)]), own);

    assert!(from("http://100.64.0.9:41233"));
    assert!(from("HTTP://100.64.0.9:41233"));
    assert!(!from("http://100.64.0.9:41234"));
    assert!(!from("http://100.64.0.9"));
    assert!(!from("null"));
    assert!(!from("http://evil.example"));
    assert!(websocket_origin_ok(&map(&[]), own));
}

#[test]
fn every_origin_header_must_be_the_slots_own() {
    let mut headers = map(&[("origin", "http://100.64.0.9:41233")]);

    headers.append(
        "origin",
        HeaderValue::from_static("http://100.64.0.9:41234"),
    );

    assert!(!websocket_origin_ok(&headers, "100.64.0.9:41233"));
}

#[test]
fn upgrade_without_the_connection_token_is_not_a_websocket() {
    assert!(!is_websocket(&map(&[("upgrade", "websocket")])));
    assert!(!is_websocket(&map(&[("connection", "upgrade")])));
}

#[test]
fn a_host_header_is_echoed_only_when_it_is_plain() {
    assert_eq!(
        public_host(&map(&[("host", "100.64.0.9:41233")])).as_deref(),
        Some("100.64.0.9:41233")
    );
    assert_eq!(
        public_host(&map(&[("host", "[fd7a::1]:41233")])).as_deref(),
        Some("[fd7a::1]:41233")
    );

    for bad in ["a b", "a/b", "a\"b", "<x>", "a;b", ""] {
        let headers = map(&[("host", bad)]);

        assert_eq!(public_host(&headers), None, "{bad:?}");
    }
}
