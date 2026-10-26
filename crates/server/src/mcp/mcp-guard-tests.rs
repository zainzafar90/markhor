#![allow(clippy::unwrap_used)]

use axum::http::HeaderValue;

use super::*;

fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
    let mut map = HeaderMap::new();

    for (name, value) in pairs {
        map.insert(*name, HeaderValue::from_static(value));
    }

    map
}

#[test]
fn a_loopback_host_with_a_bearer_token_passes() {
    let map = headers(&[
        ("host", "127.0.0.1:4000"),
        ("authorization", "Bearer zmcp_a"),
    ]);

    assert_eq!(check_headers(&map), Ok("zmcp_a"));
}

#[test]
fn a_rebound_dns_name_is_refused_before_any_token_check() {
    let map = headers(&[
        ("host", "evil.example:4000"),
        ("authorization", "Bearer zmcp_a"),
    ]);

    assert_eq!(check_headers(&map), Err(Refusal::NotLoopback));
}

#[test]
fn a_browser_origin_from_another_site_is_refused() {
    let map = headers(&[
        ("host", "127.0.0.1:4000"),
        ("origin", "https://evil.example"),
        ("authorization", "Bearer zmcp_a"),
    ]);

    assert_eq!(check_headers(&map), Err(Refusal::NotLoopback));
}

#[test]
fn a_loopback_origin_is_allowed() {
    let map = headers(&[
        ("host", "localhost:4000"),
        ("origin", "http://localhost:5173"),
        ("authorization", "Bearer zmcp_a"),
    ]);

    assert_eq!(check_headers(&map), Ok("zmcp_a"));
}

#[test]
fn a_missing_or_empty_token_is_refused() {
    let none = headers(&[("host", "127.0.0.1:4000")]);
    let empty = headers(&[("host", "127.0.0.1:4000"), ("authorization", "Bearer  ")]);
    let basic = headers(&[("host", "127.0.0.1:4000"), ("authorization", "Basic abc")]);

    assert_eq!(check_headers(&none), Err(Refusal::NoToken));
    assert_eq!(check_headers(&empty), Err(Refusal::NoToken));
    assert_eq!(check_headers(&basic), Err(Refusal::NoToken));
}

#[test]
fn the_ipv6_loopback_host_counts() {
    let map = headers(&[("host", "[::1]:4000"), ("authorization", "Bearer zmcp_a")]);

    assert_eq!(check_headers(&map), Ok("zmcp_a"));
}
